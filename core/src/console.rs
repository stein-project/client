/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The launcher's console: reading the game's session log (`logs/stein/latest.log`, which the Stein Bridge writes line
//! by line from boot) as it grows, and the archived sessions (`logs/stein/<date>-<n>.zip`).
//!
//! The file, not the game's output, because the benchmark reopens the game as processes the launcher did not start.
//! The reader is incremental: the interface keeps the offset it reached and the session's identity (the file's first
//! line, which carries the session's start time) and asks for what came after. When the game starts a new session the
//! file is archived and created again, so a different first line, or a file shorter than the offset, starts over.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Serialize;

use crate::paths::Root;

/// On a first read (or a new session) only this much of the end of the file is read: a long session must not freeze
/// the console.
const FIRST_TAIL: u64 = 4 << 20;
/// At most this much per poll; the rest comes on the next.
const MAX_CHUNK: u64 = 2 << 20;
/// Archived sessions: only the end of a log this long is shown.
const MAX_ARCHIVED: u64 = 8 << 20;
/// The identity is the start of the first line.
const ID_LEN: usize = 200;

/// What came after an offset.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Chunk {
    /// The session's identity: pass it back with the offset.
    pub id: String,
    /// Where the next read starts.
    pub offset: u64,
    pub lines: Vec<String>,
    /// A new session (or the file shrank): the lines replace what was shown.
    pub reset: bool,
    /// There is a session log at all.
    pub exists: bool,
}

/// An archived session.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// The zip's name ("2026-12-19-2.zip").
    pub name: String,
    pub size: u64,
    /// Unix milliseconds.
    pub modified: u64,
}

/// The game's session logs folder.
pub fn dir(root: &Root) -> PathBuf {
    root.dir().join("logs").join("stein")
}

/// The lines of the current session after `offset`, given the session `id` the caller had.
pub fn read(root: &Root, id: &str, offset: u64) -> Chunk {
    read_file(&dir(root).join("latest.log"), id, offset)
}

fn read_file(path: &Path, id: &str, offset: u64) -> Chunk {
    // Between two sessions the file is briefly missing: what was shown stays until the next one appears.
    let none = Chunk { id: id.to_string(), offset, lines: Vec::new(), reset: false, exists: false };
    let Ok(mut f) = std::fs::File::open(path) else { return none };
    let Ok(len) = f.metadata().map(|m| m.len()) else { return none };
    let current = identity(&mut f);
    let reset = current != id || len < offset;
    let start = if reset { len.saturating_sub(FIRST_TAIL) } else { offset };
    let end = len.min(start + MAX_CHUNK);
    let mut buf = vec![0u8; (end - start) as usize];
    if f.seek(SeekFrom::Start(start)).is_err() || f.read_exact(&mut buf).is_err() {
        return Chunk { id: current, offset: start, lines: Vec::new(), reset, exists: true };
    }
    // Only whole lines: a line still being written comes on the next read. A chunk with no line break at all (a
    // gigantic line) goes as it is, or the reader would never move on.
    let whole = match buf.iter().rposition(|b| *b == b'\n') {
        Some(i) => i + 1,
        None if buf.len() as u64 == MAX_CHUNK => buf.len(),
        None => 0,
    };
    let mut text = &buf[..whole];
    // Starting mid-file (the tail of a long session): the first, cut line is dropped.
    if reset && start > 0 {
        let cut = text.iter().position(|b| *b == b'\n').map(|i| i + 1).unwrap_or(text.len());
        text = &text[cut..];
    }
    Chunk { id: current, offset: start + whole as u64, lines: lines(text), reset, exists: true }
}

fn identity(f: &mut std::fs::File) -> String {
    let mut head = vec![0u8; ID_LEN];
    let n = f.read(&mut head).unwrap_or(0);
    head.truncate(n);
    let line = head.split(|b| *b == b'\n').next().unwrap_or(&[]);
    String::from_utf8_lossy(line).trim_end().to_string()
}

fn lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes).lines().map(|l| l.trim_end_matches('\r').to_string()).collect()
}

/// The archived sessions, newest first.
pub fn sessions(root: &Root) -> Vec<Session> {
    let Ok(read) = std::fs::read_dir(dir(root)) else { return Vec::new() };
    let mut out: Vec<Session> = read
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            if !is_archive(&name) {
                return None;
            }
            let m = e.metadata().ok()?;
            let modified = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
            Some(Session { name, size: m.len(), modified })
        })
        .collect();
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.name.cmp(&a.name)));
    out
}

/// The session log inside an archive (its `latest.log`, or the first `.log` in it).
pub fn read_archived(root: &Root, name: &str) -> Result<Vec<String>> {
    // Only a bare archive name: never a path the interface could point anywhere.
    if !is_archive(name) {
        bail!("not a session archive: {name}");
    }
    let path = dir(root).join(name);
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&path)?).context("reading the session archive")?;
    let entry = (0..zip.len())
        .filter_map(|i| zip.name_for_index(i).map(|n| (i, n.to_string())))
        .min_by_key(|(_, n)| (n != "latest.log", !n.ends_with(".log")))
        .map(|(i, _)| i)
        .context("the archive has no log")?;
    let mut file = zip.by_index(entry)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let cut = bytes.len().saturating_sub(MAX_ARCHIVED as usize);
    Ok(lines(&bytes[cut..]))
}

/// `YYYY-MM-DD-N.zip`, the Stein Bridge's archive names.
pub fn is_archive(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".zip") else { return false };
    let b = stem.as_bytes();
    b.len() >= 12
        && b[..10].iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
        && b[10] == b'-'
        && b[11..].iter().all(u8::is_ascii_digit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn follows_the_file_and_spots_a_new_session() {
        let d = std::env::temp_dir().join(format!("stein-console-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let root = Root::at(&d);
        assert!(!read(&root, "", 0).exists);
        std::fs::create_dir_all(dir(&root)).unwrap();
        let log = dir(&root).join("latest.log");
        std::fs::write(&log, "--- session A ---\n[gfx] one\n[gfx] tw").unwrap();
        let c = read(&root, "", 0);
        assert!(c.reset && c.exists);
        assert_eq!(c.lines, vec!["--- session A ---", "[gfx] one"]);
        std::fs::OpenOptions::new().append(true).open(&log).unwrap().write_all(b"o\r\n[watchdog] hitch\n").unwrap();
        let c2 = read(&root, &c.id, c.offset);
        assert!(!c2.reset);
        assert_eq!(c2.lines, vec!["[gfx] two", "[watchdog] hitch"]);
        let c3 = read(&root, &c2.id, c2.offset);
        assert!(c3.lines.is_empty() && !c3.reset);
        // A new session: the file is created again with another header.
        std::fs::write(&log, "--- session B ---\n").unwrap();
        let c4 = read(&root, &c3.id, c3.offset);
        assert!(c4.reset);
        assert_eq!(c4.lines, vec!["--- session B ---"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn archived_sessions() {
        let d = std::env::temp_dir().join(format!("stein-console-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let root = Root::at(&d);
        std::fs::create_dir_all(dir(&root)).unwrap();
        let zip_path = dir(&root).join("2026-12-19-1.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        w.start_file("rede.log", o).unwrap();
        w.write_all(b"net\n").unwrap();
        w.start_file("latest.log", o).unwrap();
        w.write_all(b"a\nb\n").unwrap();
        w.finish().unwrap();
        std::fs::write(dir(&root).join("notes.zip"), b"x").unwrap();
        let s = sessions(&root);
        assert_eq!(s.len(), 1);
        assert_eq!(read_archived(&root, &s[0].name).unwrap(), vec!["a", "b"]);
        assert!(read_archived(&root, "../x.zip").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
