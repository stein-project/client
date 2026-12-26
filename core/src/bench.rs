/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! Following the game's built-in benchmark from the launcher. The benchmark reopens the game once per graphics mode,
//! as new processes the launcher did not start, so it is followed by the status file the game rewrites on every change
//! (`logs/stein/bench-status.json`), not by the launcher's child process.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::paths::Root;

/// With no update for this long while the run is not over, the game may have closed (or hung).
pub const STALE_MS: u64 = 60_000;

/// One graphics mode measured.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModeResult {
    pub mode: String,
    /// Average frames per second.
    pub fps: f64,
    /// The 1% low.
    pub low1: f64,
}

/// The game's `bench-status.json`. Every field is optional on read: a status from an older or newer game still shows
/// what it can.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Status {
    pub session: String,
    /// "opening", "running", "reopening", "done" or "failed".
    pub state: String,
    pub mode: String,
    pub modes_left: Vec<String>,
    pub part: String,
    pub part_index: u32,
    pub parts: u32,
    /// The last thing that happened, as one line.
    pub event: String,
    /// The final report (a zip), once `state` is "done".
    pub report: Option<String>,
    pub results: Vec<ModeResult>,
    /// The game process measuring now.
    pub pid: Option<u32>,
    /// When the game last wrote the file, in Unix milliseconds.
    pub time: u64,
}

impl Status {
    pub fn finished(&self) -> bool {
        self.state == "done" || self.state == "failed"
    }
}

/// The status and whether it went quiet.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub status: Option<Status>,
    /// Not finished and silent for over [`STALE_MS`].
    pub stale: bool,
}

pub fn path(root: &Root) -> std::path::PathBuf {
    root.dir().join("logs").join("stein").join("bench-status.json")
}

/// Removes the previous run's status, so a new run never shows the old result while the game opens.
pub fn clear(root: &Root) {
    let _ = std::fs::remove_file(path(root));
}

/// The current status. A file being replaced at this instant reads as missing for one poll; that is fine.
pub fn status(root: &Root) -> View {
    let file = path(root);
    let status: Option<Status> = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let now = now_ms();
    let stale = status.as_ref().is_some_and(|s| {
        // The file's own clock when the game did not write one.
        let written = if s.time > 0 { s.time } else { modified_ms(&file).unwrap_or(now) };
        !s.finished() && now.saturating_sub(written) > STALE_MS
    });
    View { status, stale }
}

/// Stops the run: ends the game process named in the status file, and only that one, after checking it is Java.
pub fn cancel(root: &Root) -> Result<()> {
    let View { status, .. } = status(root);
    let Some(s) = status else { bail!("no benchmark is running") };
    if s.finished() {
        return Ok(());
    }
    let pid = s.pid.filter(|p| *p > 0).context("the benchmark status has no process")?;
    if !is_java(pid) {
        bail!("process {pid} is not the game");
    }
    crate::launcherlog::info(root, &format!("benchmark cancelled: ending the game (pid {pid})"));
    kill(pid)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn modified_ms(file: &std::path::Path) -> Option<u64> {
    let t = file.metadata().ok()?.modified().ok()?;
    Some(t.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64)
}

/// The process exists and runs Java: a pid from a file may have been reused by something else since.
#[cfg(windows)]
fn is_java(pid: u32) -> bool {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .creation_flags(0x0800_0000)
        .output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("java")).unwrap_or(false)
}

#[cfg(not(windows))]
fn is_java(pid: u32) -> bool {
    let out = std::process::Command::new("ps").args(["-p", &pid.to_string(), "-o", "comm="]).output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("java")).unwrap_or(false)
}

#[cfg(windows)]
fn kill(pid: u32) -> Result<()> {
    use std::os::windows::process::CommandExt;
    let status = std::process::Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .creation_flags(0x0800_0000)
        .status()
        .context("could not run taskkill")?;
    anyhow::ensure!(status.success(), "taskkill failed for {pid}");
    Ok(())
}

#[cfg(not(windows))]
fn kill(pid: u32) -> Result<()> {
    let status = std::process::Command::new("kill").arg(pid.to_string()).status().context("could not run kill")?;
    anyhow::ensure!(status.success(), "kill failed for {pid}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_status_and_spots_a_silent_run() {
        let d = std::env::temp_dir().join(format!("stein-bench-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let root = Root::at(&d);
        assert!(status(&root).status.is_none());
        std::fs::create_dir_all(path(&root).parent().unwrap()).unwrap();
        let json = r#"{"session":"2026-12-19_10-00-00","state":"running","mode":"vulkan","modesLeft":["opengl"],
            "part":"fight_close","partIndex":3,"parts":9,"event":"e","report":null,
            "results":[{"mode":"vulkan","fps":1234.5,"low1":456.7}],"pid":12345,"time":1,"future":true}"#;
        std::fs::write(path(&root), json).unwrap();
        let v = status(&root);
        let s = v.status.unwrap();
        assert_eq!((s.part_index, s.parts, s.results[0].low1), (3, 9, 456.7));
        assert!(v.stale);
        std::fs::write(path(&root), json.replace("\"running\"", "\"done\"")).unwrap();
        assert!(!status(&root).stale);
        clear(&root);
        assert!(status(&root).status.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
