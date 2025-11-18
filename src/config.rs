use crate::{error::Error, fill};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub struct PreparedConfig {
    path: PathBuf,
    has_fill: bool,
    _tempfile: Option<NamedTempFile>,
}

impl PreparedConfig {
    pub fn new(original: &Path) -> Result<Self, Error> {
        let contents = fs::read_to_string(original)?;
        if contents.contains("$fill") {
            let rewritten = contents.replace(
                "$fill",
                &format!("{}$fill{}", fill::FILL_START_MARKER, fill::FILL_END_MARKER),
            );
            let mut tempfile = NamedTempFile::new()?;
            tempfile.write_all(rewritten.as_bytes())?;

            Ok(Self {
                path: tempfile.path().to_path_buf(),
                has_fill: true,
                _tempfile: Some(tempfile),
            })
        } else {
            Ok(Self {
                path: original.to_path_buf(),
                has_fill: false,
                _tempfile: None,
            })
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn has_fill(&self) -> bool {
        self.has_fill
    }
}
