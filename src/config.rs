use crate::{
    error::Error,
    fill::{FILL_END_MARKER, FILL_START_MARKER},
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub struct PreparedConfig {
    path: PathBuf,
    fill_symbol: String,
    has_fill_marker: bool,
    _tempfile: Option<NamedTempFile>,
}

impl PreparedConfig {
    pub fn new(original: &Path) -> Result<Self, Error> {
        let contents = fs::read_to_string(original)?;
        let fill_symbol = parse_fill_symbol(&contents).unwrap_or_else(|| " ".to_string());
        let needs_marker = contents.contains("$fill");

        if needs_marker {
            let start = escape_marker(FILL_START_MARKER);
            let end = escape_marker(FILL_END_MARKER);
            let rewritten = contents.replacen("$fill", &format!("{start}$fill{end}"), 1);

            let mut tempfile = NamedTempFile::new()?;
            tempfile.write_all(rewritten.as_bytes())?;

            return Ok(Self {
                path: tempfile.path().to_path_buf(),
                fill_symbol,
                has_fill_marker: true,
                _tempfile: Some(tempfile),
            });
        }

        Ok(Self {
            path: original.to_path_buf(),
            fill_symbol,
            has_fill_marker: false,
            _tempfile: None,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn fill_symbol(&self) -> &str {
        &self.fill_symbol
    }

    pub fn has_fill_marker(&self) -> bool {
        self.has_fill_marker
    }
}

fn parse_fill_symbol(input: &str) -> Option<String> {
    let mut in_fill_block = false;

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_fill_block = trimmed.eq_ignore_ascii_case("[fill]");
            continue;
        }

        if !in_fill_block {
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("symbol") {
            let value = rest
                .splitn(2, '=')
                .nth(1)?
                .split('#')
                .next()
                .unwrap()
                .trim();
            return Some(unquote(value));
        }
    }

    None
}

fn unquote(value: &str) -> String {
    let v = value.trim();
    if v.len() >= 2 {
        let bytes = v.as_bytes();
        let start = bytes.first().copied();
        let end = bytes.last().copied();
        if let (Some(b_start), Some(b_end)) = (start, end) {
            if (b_start == b'"' && b_end == b'"') || (b_start == b'\'' && b_end == b'\'') {
                return v[1..v.len() - 1].replace("\\\"", "\"").replace("\\'", "'");
            }
        }
    }
    v.to_string()
}

fn escape_marker(marker: &str) -> String {
    marker
        .chars()
        .map(|ch| format!("\\u{:04X}", ch as u32))
        .collect::<Vec<_>>()
        .join("")
}
