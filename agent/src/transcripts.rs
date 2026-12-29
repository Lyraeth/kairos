use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Resume each session at the last complete line, without keeping the contents.
pub fn read_new(
    folder: &Path,
    start: SystemTime,
    mut offsets: HashMap<PathBuf, u64>,
    mut visit: impl FnMut(&[u8]),
) -> HashMap<PathBuf, u64> {
    let mut next = HashMap::new();
    for (path, length) in transcripts_since(folder, start) {
        let offset = offsets.remove(&path).filter(|&pos| pos <= length).unwrap_or(0);
        let position = if offset == length {
            offset
        } else {
            read_lines(&path, offset, &mut visit).unwrap_or(offset)
        };
        next.insert(path, position);
    }
    next
}

fn read_lines(path: &Path, mut offset: u64, visit: &mut impl FnMut(&[u8])) -> io::Result<u64> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut lines = BufReader::new(file);
    let mut line = Vec::new();

    // A line without its ending is still being written, so it waits for the next refresh.
    while lines.read_until(b'\n', &mut line)? > 0 && line.ends_with(b"\n") {
        offset += line.len() as u64;
        visit(&line);
        line.clear();
    }
    Ok(offset)
}

/// Session transcripts changed since the cutoff, including long-running sessions in older folders.
fn transcripts_since(folder: &Path, start: SystemTime) -> Vec<(PathBuf, u64)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];

    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };

            if kind.is_dir() {
                folders.push(path);
                continue;
            }
            if !kind.is_file() || !path.extension().is_some_and(|extension| extension == "jsonl") {
                continue;
            }

            // Windows directory entries can report zero bytes until the writer closes the file.
            #[cfg(windows)]
            let metadata = File::open(&path).and_then(|file| file.metadata());
            #[cfg(not(windows))]
            let metadata = entry.metadata();
            if let Ok(details) = metadata
                && details.modified().is_ok_and(|modified| modified >= start)
            {
                found.push((path, details.len()));
            }
        }
    }

    found
}
