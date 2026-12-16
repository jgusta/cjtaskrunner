use crate::task_file::parse_task_header;

pub(crate) fn format_taskfile_source(source: &str) -> String {
    let mut formatted = String::new();
    let mut next_indent = None;
    for raw_line in source.split_inclusive('\n') {
        let has_newline = raw_line.ends_with('\n');
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let trimmed = line.trim_end_matches([' ', '\t']);
        // Trimming after a backslash can turn a literal line ending into a continuation.
        let line = if trimmed.ends_with('\\') {
            line
        } else {
            trimmed
        };
        let (width, content) = split_indent(line);
        let continued = next_indent.is_some();
        let indent = next_indent.unwrap_or_else(|| {
            if width == 0 {
                0
            } else {
                normalize_indent(width)
            }
        });
        let continues = has_newline && line.ends_with('\\');
        next_indent = continues.then_some(if continued { indent } else { indent + 2 });

        if !content.is_empty() {
            formatted.push_str(&" ".repeat(indent));
            if continued || continues || content.starts_with("@pragma from ") {
                formatted.push_str(content);
            } else {
                formatted.push_str(&normalize_task_header(content));
            }
        }
        // Adding a final newline after a backslash can also change the parsed command.
        if has_newline || !line.ends_with('\\') {
            formatted.push('\n');
        }
    }
    formatted
}

fn normalize_task_header(content: &str) -> String {
    match parse_task_header(content) {
        Ok((name, arguments)) if !arguments.is_empty() => {
            format!("{name} ({}):", arguments.join(", "))
        }
        _ => content.to_string(),
    }
}

fn split_indent(line: &str) -> (usize, &str) {
    let mut width = 0;
    let mut end = 0;
    for (index, ch) in line.char_indices() {
        match ch {
            ' ' => {
                width += 1;
                end = index + 1;
            }
            '\t' => {
                width += 2;
                end = index + 1;
            }
            _ => break,
        }
    }
    (width, &line[end..])
}

fn normalize_indent(width: usize) -> usize {
    if width <= 2 {
        2
    } else {
        width - (width % 2)
    }
}
