/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The launcher's own log: `logs/stein-client/launcher/latest.log`, one file per launcher session. When the launcher
//! opens, the previous session's file becomes `<date>-<n>.log` next to it and only the newest [`KEEP`] stay.
//!
//! Every line goes through [`crate::redact`]: the log is what a player sends to whoever helps, so it must never carry
//! the session token, an e-mail or the Windows user name. Before, the launcher appended to one `launcher.log` that only
//! had errors and grew across sessions; a session file says what happened this time, in order (downloads, updates,
//! checks, the game's command line, errors).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::paths::Root;

/// Sessions kept besides the current one.
pub const KEEP: usize = 50;

const LATEST: &str = "latest.log";

/// Lines from different threads (a download and the UI) must not interleave mid-line.
static WRITE: Mutex<()> = Mutex::new(());

/// The folder of the launcher's session logs.
pub fn dir(root: &Root) -> PathBuf {
    root.logs().join("launcher")
}

/// This session's file.
pub fn path(root: &Root) -> PathBuf {
    dir(root).join(LATEST)
}

/// Starts a session: archives the previous one and writes the header. Called once when the launcher opens.
pub fn start(root: &Root) {
    let dir = dir(root);
    let _ = std::fs::create_dir_all(&dir);
    let latest = dir.join(LATEST);
    if std::fs::metadata(&latest).map(|m| m.len() > 0).unwrap_or(false) {
        let day = latest
            .metadata()
            .and_then(|m| m.modified())
            .map(chrono::DateTime::<chrono::Local>::from)
            .unwrap_or_else(|_| chrono::Local::now())
            .format("%Y-%m-%d")
            .to_string();
        if let Some(to) = (1..10_000).map(|n| dir.join(format!("{day}-{n}.log"))).find(|p| !p.exists()) {
            let _ = std::fs::rename(&latest, to);
        }
    } else {
        let _ = std::fs::remove_file(&latest);
    }
    prune(&dir);
    info(
        root,
        &format!(
            "Stein Client {} on {} {}{}, folder {}",
            crate::VERSION,
            std::env::consts::OS,
            std::env::consts::ARCH,
            if root.is_portable() { " (portable)" } else { "" },
            root.dir().display()
        ),
    );
}

/// An informational line.
pub fn info(root: &Root, message: &str) {
    write(root, "INFO", message);
}

/// A warning: something went wrong and the launcher carried on.
pub fn warn(root: &Root, message: &str) {
    write(root, "WARN", message);
}

/// An error, with its whole chain.
pub fn error(root: &Root, message: &str) {
    write(root, "ERROR", message);
}

fn write(root: &Root, level: &str, message: &str) {
    let _guard = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = dir(root);
    let _ = std::fs::create_dir_all(&dir);
    let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(LATEST)) else { return };
    let time = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    for line in crate::redact::text(message, &[]).lines() {
        let _ = writeln!(f, "[{time}] [{level}] {line}");
    }
}

/// The session files, newest first: this one, then the archived `<date>-<n>.log`.
pub fn sessions(root: &Root) -> Vec<PathBuf> {
    let dir = dir(root);
    let mut out: Vec<PathBuf> = Vec::new();
    let latest = dir.join(LATEST);
    if latest.is_file() {
        out.push(latest);
    }
    out.extend(archived(&dir).into_iter().rev().map(|(_, p)| p));
    out
}

/// The archived sessions, oldest first.
fn archived(dir: &Path) -> Vec<(std::time::SystemTime, PathBuf)> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut logs: Vec<_> = read
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n != LATEST && n.ends_with(".log")))
        .filter_map(|p| Some((p.metadata().and_then(|m| m.modified()).ok()?, p)))
        .collect();
    logs.sort();
    logs
}

fn prune(dir: &Path) {
    let logs = archived(dir);
    if logs.len() > KEEP {
        for (_, p) in &logs[..logs.len() - KEEP] {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_rotate_and_lines_are_redacted() {
        let d = std::env::temp_dir().join(format!("stein-launcherlog-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let root = Root::at(&d);
        start(&root);
        info(&root, "signed in as someone@example.com from C:\\Users\\Jo\\x");
        let text = std::fs::read_to_string(path(&root)).unwrap();
        assert!(text.contains("[INFO] signed in as <email> from C:\\Users\\<user>\\x"), "{text}");
        start(&root);
        assert_eq!(sessions(&root).len(), 2);
        for _ in 0..KEEP + 3 {
            info(&root, "x");
            start(&root);
        }
        assert_eq!(sessions(&root).len(), KEEP + 1);
        let _ = std::fs::remove_dir_all(&d);
    }
}
