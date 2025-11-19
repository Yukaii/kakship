use unicode_width::UnicodeWidthStr;

// Use C1 control characters so Starship treats them as zero-width markers
pub const FILL_START_MARKER: &str = "\u{0010}\u{0011}";
pub const FILL_END_MARKER: &str = "\u{0012}\u{0013}";

pub fn adjust_output(input: &str, delta: isize, symbol: &str) -> String {
    let mut result = if let Some((start, end)) = find_fill_range(input) {
        let marker_end = start + FILL_START_MARKER.len();
        let fill_content = &input[marker_end..end];
        let before = &input[..start];
        let after = &input[end + FILL_END_MARKER.len()..];
        let adjusted = if delta == 0 {
            fill_content.to_string()
        } else {
            rebuild_fill_content(fill_content, delta, symbol)
        };

        let mut buffer = String::with_capacity(input.len() + adjusted.len());
        buffer.push_str(before);
        buffer.push_str(&adjusted);
        buffer.push_str(after);
        buffer
    } else {
        input.to_string()
    };

    if result.contains(FILL_START_MARKER) {
        result = result.replace(FILL_START_MARKER, "");
    }
    if result.contains(FILL_END_MARKER) {
        result = result.replace(FILL_END_MARKER, "");
    }
    result
}

fn find_fill_range(input: &str) -> Option<(usize, usize)> {
    let start = input.find(FILL_START_MARKER)?;
    let after_start = start + FILL_START_MARKER.len();
    let end = input[after_start..].find(FILL_END_MARKER)? + after_start;
    Some((start, end))
}

fn rebuild_fill_content(content: &str, delta: isize, symbol: &str) -> String {
    let (prefix, text, suffix) = split_fill_segments(content);
    let mut buffer = text.to_string();
    apply_delta(&mut buffer, delta, symbol);
    let mut result = String::with_capacity(prefix.len() + buffer.len() + suffix.len());
    result.push_str(prefix);
    result.push_str(&buffer);
    result.push_str(suffix);
    result
}

fn split_fill_segments(content: &str) -> (&str, &str, &str) {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut prefix_end = 0;

    while prefix_end < len {
        match bytes[prefix_end] {
            b'\x1b' => {
                let mut idx = prefix_end + 1;
                if idx < len && bytes[idx] == b'[' {
                    idx += 1;
                    while idx < len {
                        let b = bytes[idx];
                        idx += 1;
                        if (0x40..=0x7e).contains(&b) {
                            break;
                        }
                    }
                    prefix_end = idx;
                } else {
                    prefix_end += 1;
                }
            }
            b if b < 0x20 => prefix_end += 1,
            _ => break,
        }
    }

    let mut suffix_start = len;
    while suffix_start > prefix_end {
        let idx = suffix_start - 1;
        let byte = bytes[idx];

        if byte == b'm' {
            let mut j = idx;
            let mut found = false;
            while j > prefix_end {
                j -= 1;
                if bytes[j] == b'\x1b' {
                    suffix_start = j;
                    found = true;
                    break;
                }
            }
            if found {
                continue;
            }
        }

        if byte < 0x20 {
            suffix_start -= 1;
            continue;
        }
        break;
    }

    (
        &content[..prefix_end],
        &content[prefix_end..suffix_start],
        &content[suffix_start..],
    )
}

fn apply_delta(buffer: &mut String, delta: isize, symbol: &str) {
    if delta == 0 {
        return;
    }

    let unit = if symbol.is_empty() { " " } else { symbol };
    let mut unit_width = UnicodeWidthStr::width(unit);
    if unit_width == 0 {
        unit_width = 1;
    }

    if delta > 0 {
        let mut remaining = delta;
        while remaining > 0 {
            buffer.push_str(unit);
            remaining -= unit_width as isize;
        }
    } else {
        let mut remaining = -delta;
        let unit_len = unit.len();
        while remaining > 0 {
            if buffer.len() < unit_len {
                buffer.clear();
                break;
            }
            buffer.truncate(buffer.len() - unit_len);
            remaining -= unit_width as isize;
        }
    }
}
