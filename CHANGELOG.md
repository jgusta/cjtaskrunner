# Changelog

## Automation

- This file records user-facing changes to the `cj` CLI. The VS Code extension has its own [changelog](editors/vscode-cjtaskrunner/CHANGELOG.md).

- Add entries under `Unreleased` as changes land.
`cj release:prep` moves them into a dated version section and includes the changelog in the release commit.

- After `cj release:publish` pushes the tag, GitHub Actions uses that version’s section as the release notes.

- When a tag has no changelog entries, GitHub generates its notes from the repository history.

- GitHub release notes skip the entire Meta section, including nested headings.

- A Meta-only version produces empty release notes.

## Unreleased

## [0.5.2] - 2026-12-23

### Added

- Start an inline block body with a semicolon, spaces, and a directive. For example, `@and; @task build` runs the build only after the preceding expression succeeds.

## [0.5.0] - 2026-12-17

### Added

- Use `@eval` to select the `patch`, `minor`, `major`, `pre`, or `release` version directive by name. Pass a version name and, for `pre`, a prerelease value.
- Use `@install <source> <destination>` to copy a file and make it executable, or copy a directory’s contents. Missing destination directories are created with mode `755` on Unix.
- Use `@addpath <path>` to prepend a directory to `PATH` for subsequent commands. The change follows the same scope as `@export`.

### Fixed

- `cj --format` aligns backslash continuations one level deeper than the first line without changing how the parser joins the command.
- The language server now checks continued lines as a single logical line, so indentation on a continuation no longer triggers mixed-indentation diagnostics.

### Meta

- Run `cj extension:bump <level>` to update the extension version and promote its changelog entries.

- CHANGELOG.md is now fully automated.

- Meta entries stay in the repository changelog and README. GitHub release notes skip the entire Meta section, including nested headings.

The annotated Git tag contains only the release version as its message, but the linked commit has the changelog notes.

## [0.4.0] - 2026-12-11

### Added

- Read full directive documentation with `cj --directives <directive>` or `cj -d <directive>`. Run either flag without a directive to list the reference topics.
- `cj --auto` records where imported tasks came from using `@pragma from` lines.

## [0.3.1] - 2026-10-29

### Added

- Continue a task expression across physical lines with a trailing backslash.
- Use `@regex-replace` for regular-expression replacements.

### Changed

- Show the installed CLI version in help and task listings.
- Import package scripts with a single colon as nested tasks. Script names with more than one colon are imported as flat tasks with the colons removed.

## [0.3.0] - 2026-10-29

### Added

- Use `cj --version` to display the CLI version.
- Create and extract ZIP archives with `@zip` and `@unzip`.

### Changed

- Start the language server with `cj --lsp` in place of `cj lsp`.

### Removed

- Removed the `--default` and `-d` command-line options.

## [0.2.0] - 2026-10-10

### Changed

- Referencing an undefined variable now reports an error. Use `${NAME?}` when an empty fallback is intentional.

### Fixed

- Fixed installer and release packaging issues.

## [0.1.4] - 2026-09-27

- Updated the bundled CJTaskrunner skill to use less context.

## [0.1.2] - 2026-09-24

### Added

- List tasks by passing a directory or recognized taskfile path as the only argument to `cj`.

### Fixed

- Corrected the Homebrew formula.

## [0.1.1] - 2026-08-28

### Changed

- Reduced tree and file-path work while loading taskfiles.
- Updated the Homebrew workflow to use GitHub Releases.

## [0.1.0] - 2026-08-11

- First numbered CLI release. Run or list tasks from `cjtasks`, import existing scripts with `cj --auto`, and open a taskfile with `cj -e`.

## [0.0.0-alpha] - 2026-08-11

- Initial tagged preview of the CLI and release workflow.
