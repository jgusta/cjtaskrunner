use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{CjError, CjResult};

pub(super) fn install(base: &Path, argv: &[String], line: usize) -> CjResult<()> {
    let [source_arg, destination_arg] = argv else {
        return Err(syntax_error(line));
    };
    if source_arg.is_empty() || destination_arg.is_empty() {
        return Err(syntax_error(line));
    }

    // Components remove trailing separators while preserving filesystem roots.
    let source = base
        .join(Path::new(source_arg))
        .components()
        .collect::<PathBuf>();
    let destination = base.join(destination_arg);
    let metadata = fs::metadata(&source).map_err(|error| {
        failure(
            line,
            "inspect source",
            &source,
            error,
            "Check that the source exists and is readable.",
        )
    })?;
    if metadata.is_dir() {
        let root = fs::canonicalize(&source).map_err(|error| {
            failure(
                line,
                "resolve source directory",
                &source,
                error,
                "Check access to the source and its parent directories.",
            )
        })?;
        copy_contents(&source, &destination, &root, line)
    } else if metadata.is_file() {
        if source_arg.ends_with(std::path::is_separator) {
            return Err(CjError::new(format!(
                "line {line}: @install source '{}' is a file with a trailing separator. Remove the trailing slash.",
                source.display()
            )));
        }
        let name = source.file_name().ok_or_else(|| syntax_error(line))?;
        ensure_directory(&destination, None, line)?;
        install_entry(&source, &destination.join(name), true, line)
    } else {
        Err(unsupported_source(line, &source))
    }
}

fn syntax_error(line: usize) -> CjError {
    CjError::new(format!(
        "line {line}: @install expects a source and a destination directory. Use @install <source> <destination> and quote paths containing spaces."
    ))
}

fn failure(line: usize, action: &str, path: &Path, error: io::Error, fix: &str) -> CjError {
    CjError::new(format!(
        "line {line}: @install: CJTaskrunner was unable to {action} '{}': {error}. {fix}",
        path.display()
    ))
}

fn unsupported_source(line: usize, path: &Path) -> CjError {
    CjError::new(format!(
        "line {line}: @install cannot copy the special file '{}'. Supply a regular file or remove the special file from the source directory.",
        path.display()
    ))
}

fn ensure_directory(path: &Path, source_root: Option<&Path>, line: usize) -> CjResult<()> {
    match fs::canonicalize(path) {
        Ok(resolved) => {
            if source_root.is_some_and(|root| resolved.starts_with(root)) {
                return Err(CjError::new(format!(
                    "line {line}: @install destination '{}' is inside the source directory. Choose a destination outside the source.",
                    path.display()
                )));
            }
            if resolved.is_dir() {
                return Ok(());
            }
            return Err(CjError::new(format!(
                "line {line}: @install destination '{}' must be a directory, but it is a file. Choose a directory or move the file first.",
                path.display()
            )));
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            return Err(failure(
                line,
                "access destination directory",
                path,
                error,
                "Check that the path contains only directories and that you can access them.",
            ));
        }
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_directory(parent, source_root, line)?;
    }
    match fs::create_dir(path) {
        Ok(()) => set_directory_permissions(path, line),
        Err(error) if error.kind() == ErrorKind::AlreadyExists && path.is_dir() => {
            ensure_directory(path, source_root, line)
        }
        Err(error) => Err(failure(
            line,
            "create destination directory",
            path,
            error,
            "Check that the parent is writable and move any file blocking the path.",
        )),
    }
}

#[cfg(unix)]
fn set_directory_permissions(path: &Path, line: usize) -> CjResult<()> {
    use std::os::unix::fs::{chown, MetadataExt, PermissionsExt};

    let configure = || -> io::Result<()> {
        let metadata = fs::metadata(path)?;
        let group = unsafe { libc::getegid() };
        if metadata.gid() != group {
            chown(path, None, Some(group))?;
        }
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
    };
    configure().map_err(|error| failure(line, "set permissions or ownership for newly created directory", path, error,
        "Check that you own the new directory and can set its group and mode to 755, or use another destination."))
}

#[cfg(not(unix))]
fn set_directory_permissions(_: &Path, _: usize) -> CjResult<()> {
    Ok(())
}

fn copy_contents(source: &Path, destination: &Path, root: &Path, line: usize) -> CjResult<()> {
    ensure_directory(destination, Some(root), line)?;
    let read_error = |error| {
        failure(
            line,
            "read source directory",
            source,
            error,
            "Check that the source directory is readable and searchable.",
        )
    };
    for entry in fs::read_dir(source).map_err(read_error)? {
        let entry = entry.map_err(read_error)?;
        let source = entry.path();
        let destination = destination.join(entry.file_name());
        if entry.file_type().map_err(read_error)?.is_dir() {
            copy_contents(&source, &destination, root, line)?;
        } else {
            install_entry(&source, &destination, false, line)?;
        }
    }
    Ok(())
}

fn install_entry(source: &Path, destination: &Path, executable: bool, line: usize) -> CjResult<()> {
    let copy_error = |error| {
        failure(line, &format!("copy '{}' to", source.display()), destination, error,
        "Check that the source is readable and that you can write to the destination directory. Move any directory blocking the target file.")
    };
    let staging = staging_directory(
        destination
            .parent()
            .expect("installation destination has a parent"),
    )
    .map_err(copy_error)?;
    let staged_file = staging.join("file");
    let result = (|| {
        let metadata = if executable {
            fs::metadata(source)
        } else {
            fs::symlink_metadata(source)
        }
        .map_err(copy_error)?;
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            copy_link(source, &staged_file, file_type).map_err(copy_error)?;
        } else if file_type.is_file() {
            fs::copy(source, &staged_file).map_err(copy_error)?;
            if executable {
                set_executable(&staged_file, destination, metadata.permissions(), line)?;
            }
        } else {
            return Err(unsupported_source(line, source));
        }
        fs::rename(&staged_file, destination).map_err(copy_error)
    })();
    let _ = fs::remove_file(&staged_file);
    let _ = fs::remove_dir(&staging);
    result
}

fn staging_directory(parent: &Path) -> io::Result<PathBuf> {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    loop {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let directory = parent.join(format!(".cj-install-{}-{id}", std::process::id()));
        match builder.create(&directory) {
            Ok(()) => return Ok(directory),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

#[cfg(unix)]
fn copy_link(source: &Path, destination: &Path, _: fs::FileType) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(source)?, destination)
}

#[cfg(windows)]
fn copy_link(source: &Path, destination: &Path, kind: fs::FileType) -> io::Result<()> {
    use std::os::windows::fs::{symlink_dir, symlink_file, FileTypeExt};
    let target = fs::read_link(source)?;
    if kind.is_symlink_dir() {
        symlink_dir(target, destination)
    } else {
        symlink_file(target, destination)
    }
}

#[cfg(unix)]
fn set_executable(
    staged: &Path,
    destination: &Path,
    permissions: fs::Permissions,
    line: usize,
) -> CjResult<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(staged, fs::Permissions::from_mode(permissions.mode() | 0o111))
        .map_err(|error| failure(line, "set executable permissions for copied file", destination, error,
            "Check that you can change the copied file’s permissions or choose another destination."))
}

#[cfg(not(unix))]
fn set_executable(_: &Path, _: &Path, _: fs::Permissions, _: usize) -> CjResult<()> {
    Ok(())
}
