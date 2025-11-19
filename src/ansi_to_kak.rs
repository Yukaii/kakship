/// Simple ANSI to Kakoune face format converter that preserves repeated characters
/// Unlike kak::face::print which optimizes/collapses repeated chars
use std::fmt::Write;

pub fn convert_ansi_to_kak(input: &str) -> String {
    let mut output = String::new();
    let mut current_face = String::new();
    let mut buffered_text = String::new();
    let mut chars = input.chars().peekable();

    // Helper to flush buffered text with current face
    let flush_buffer = |output: &mut String, buffered: &mut String, face: &str| {
        if !buffered.is_empty() {
            if !face.is_empty() {
                write!(output, "{{{}}}", face).unwrap();
            }
            output.push_str(buffered);
            if !face.is_empty() {
                output.push_str("{}");
            }
            buffered.clear();
        }
    };

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // ANSI escape sequence - flush buffer and change face
            flush_buffer(&mut output, &mut buffered_text, &current_face);

            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                let mut codes = String::new();
                while let Some(&c) = chars.peek() {
                    if c == 'm' {
                        chars.next();
                        break;
                    }
                    codes.push(chars.next().unwrap());
                }
                current_face = ansi_to_face(&codes);
            }
        } else if ch == '%' {
            // Check if this is a Kakoune placeholder
            let peek_chars = chars.clone();
            let ahead: Vec<char> = peek_chars.take(5).collect();
            let ahead_str: String = ahead.iter().collect();

            if ahead_str.starts_with("val{") || ahead_str.starts_with("opt{") {
                // Flush buffer before placeholder
                flush_buffer(&mut output, &mut buffered_text, &current_face);

                // Output placeholder without face wrapping
                output.push(ch);
                while let Some(&c) = chars.peek() {
                    output.push(chars.next().unwrap());
                    if c == '}' {
                        break;
                    }
                }
            } else {
                // Regular % - add to buffer
                buffered_text.push(ch);
            }
        } else if ch == '{' && chars.peek() == Some(&'{') {
            // Kakoune builtin {{...}}
            flush_buffer(&mut output, &mut buffered_text, &current_face);

            output.push(ch);
            output.push(chars.next().unwrap()); // second {
            while let Some(c) = chars.next() {
                output.push(c);
                if c == '}' && chars.peek() == Some(&'}') {
                    output.push(chars.next().unwrap());
                    break;
                }
            }
        } else {
            // Regular character - add to buffer
            buffered_text.push(ch);
        }
    }

    // Flush remaining buffer
    flush_buffer(&mut output, &mut buffered_text, &current_face);

    output
}

fn ansi_to_face(codes: &str) -> String {
    if codes == "0" || codes.is_empty() {
        return String::new(); // reset
    }

    let mut face_parts = Vec::new();
    let codes: Vec<&str> = codes.split(';').collect();
    let mut i = 0;

    while i < codes.len() {
        match codes[i] {
            "0" => return String::new(),              // reset
            "1" => face_parts.push("+b".to_string()), // bold
            "2" => face_parts.push("+d".to_string()), // dim
            "3" => face_parts.push("+i".to_string()), // italic
            "4" => face_parts.push("+u".to_string()), // underline
            "7" => face_parts.push("+r".to_string()), // reverse

            // Foreground colors
            "30" => face_parts.insert(0, "black".to_string()),
            "31" => face_parts.insert(0, "red".to_string()),
            "32" => face_parts.insert(0, "green".to_string()),
            "33" => face_parts.insert(0, "yellow".to_string()),
            "34" => face_parts.insert(0, "blue".to_string()),
            "35" => face_parts.insert(0, "magenta".to_string()),
            "36" => face_parts.insert(0, "cyan".to_string()),
            "37" => face_parts.insert(0, "white".to_string()),
            "90" => face_parts.insert(0, "bright-black".to_string()),
            "91" => face_parts.insert(0, "bright-red".to_string()),
            "92" => face_parts.insert(0, "bright-green".to_string()),
            "93" => face_parts.insert(0, "bright-yellow".to_string()),
            "94" => face_parts.insert(0, "bright-blue".to_string()),
            "95" => face_parts.insert(0, "bright-magenta".to_string()),
            "96" => face_parts.insert(0, "bright-cyan".to_string()),
            "97" => face_parts.insert(0, "bright-white".to_string()),

            // RGB foreground (38;2;R;G;B)
            "38" if i + 4 < codes.len() && codes[i + 1] == "2" => {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    codes[i + 2].parse::<u8>(),
                    codes[i + 3].parse::<u8>(),
                    codes[i + 4].parse::<u8>(),
                ) {
                    face_parts.insert(0, format!("rgb:{:02X}{:02X}{:02X}", r, g, b));
                    i += 4;
                }
            }

            _ => {}
        }
        i += 1;
    }

    face_parts.join("")
}
