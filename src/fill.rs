pub const FILL_START_MARKER: &str = "__KAKSHIP_FILL_START__";
pub const FILL_END_MARKER: &str = "__KAKSHIP_FILL_END__";

pub fn replace_fill_with_marker(input: &str) -> String {
    if let Some((start, end)) = find_fill_range(input) {
        let before = &input[..start];
        let after = &input[end + FILL_END_MARKER.len()..];
        let mut out = String::with_capacity(before.len() + after.len() + 8);
        out.push_str(before);
        out.push_str("{<fill>}");
        out.push_str(after);
        return out;
    }
    input.replace(FILL_START_MARKER, "").replace(FILL_END_MARKER, "")
}

fn find_fill_range(input: &str) -> Option<(usize, usize)> {
    let start = input.find(FILL_START_MARKER)?;
    let after_start = start + FILL_START_MARKER.len();
    let end = input[after_start..].find(FILL_END_MARKER)? + after_start;
    Some((start, end))
}
