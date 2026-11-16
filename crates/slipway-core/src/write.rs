use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::phase::{Status, parse_phase, rewrite_status};

/// Writes a temp file in the same folder, then renames it over `path`, so readers never see a partial file.
pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let name = path.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
    let tmp = path.with_file_name(format!(".{}.{}.tmp", name.to_string_lossy(), std::process::id()));
    let result = fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(contents).and_then(|_| f.sync_all()))
        .and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// Rewrites the status of a phase file. Refuses, and leaves the file as it is, if the result is not a valid phase.
pub fn set_status(path: &Path, status: Status) -> Result<(), String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let new = rewrite_status(&content, status).ok_or("frontmatter is not closed")?;
    let file = path.file_name().and_then(|f| f.to_str()).unwrap_or_default();
    if let Some(e) = parse_phase(file, &new).error {
        return Err(e);
    }
    write_atomic(path, new.as_bytes()).map_err(|e| e.to_string())
}
