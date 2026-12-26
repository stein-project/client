/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The report a player sends to whoever helps: one zip in `logs/reports/` with the recent game and launcher sessions,
//! the newest flight recordings, the options, the mods, the launcher settings and a summary of the machine.
//!
//! Every text file goes through [`crate::redact`] on the way in (tokens, e-mails, the user name in paths); the archived
//! game sessions are unpacked and packed again for that. Flight recordings are binary and go as they are.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::Result;
use zip::write::SimpleFileOptions;

use crate::paths::Root;

/// Archived game sessions included besides the current one.
const GAME_SESSIONS: usize = 5;
/// Launcher sessions included besides the current one.
const LAUNCHER_SESSIONS: usize = 5;
/// Newest flight recordings included.
const RECORDINGS: usize = 3;
/// Crash reports included.
const CRASHES: usize = 3;
/// Only the end of a text file longer than this goes in.
const MAX_TEXT: usize = 16 << 20;

type Zip = zip::ZipWriter<std::fs::File>;

/// Builds the report and returns its path.
pub fn build(root: &Root) -> Result<PathBuf> {
    let dir = root.dir().join("logs").join("reports");
    std::fs::create_dir_all(&dir)?;
    let name = format!("stein-report-{}.zip", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S"));
    let path = dir.join(&name);
    let tmp = dir.join(format!("{name}.tmp"));
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&tmp)?);
        add_game_logs(root, &mut zip)?;
        add_launcher_logs(root, &mut zip)?;
        add_newest(&mut zip, &root.dir().join("crash-reports"), "crash-reports", ".txt", CRASHES, true)?;
        add_newest(&mut zip, &crate::console::dir(root).join("jfr"), "jfr", ".jfr", RECORDINGS, false)?;
        add_file(&mut zip, &root.dir().join("options.txt"), "options.txt")?;
        add_text(&mut zip, "mods.txt", &mods(root))?;
        add_text(&mut zip, "settings.json", &settings(root))?;
        add_text(&mut zip, "system.txt", &system(root))?;
        zip.finish()?.flush()?;
    }
    std::fs::rename(&tmp, &path)?;
    crate::launcherlog::info(root, &format!("report written: {}", path.display()));
    Ok(path)
}

fn options() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(true)
}

fn add_text(zip: &mut Zip, name: &str, text: &str) -> Result<()> {
    zip.start_file(name, options())?;
    zip.write_all(crate::redact::text(text, &[]).as_bytes())?;
    Ok(())
}

/// A text file (its end, if it is huge), redacted. A missing file is skipped.
fn add_file(zip: &mut Zip, file: &Path, name: &str) -> Result<()> {
    let Ok(bytes) = std::fs::read(file) else { return Ok(()) };
    let cut = bytes.len().saturating_sub(MAX_TEXT);
    add_text(zip, name, &String::from_utf8_lossy(&bytes[cut..]))
}

/// The current game session (every `.log` the Bridge keeps open) and the newest archived ones, unpacked.
fn add_game_logs(root: &Root, zip: &mut Zip) -> Result<()> {
    let dir = crate::console::dir(root);
    for f in files(&dir, ".log") {
        add_file(zip, &f.1, &format!("game/current/{}", file_name(&f.1)))?;
    }
    for s in crate::console::sessions(root).into_iter().take(GAME_SESSIONS) {
        let stem = s.name.trim_end_matches(".zip").to_string();
        if let Err(e) = add_archive(zip, &dir.join(&s.name), &format!("game/{stem}")) {
            add_text(zip, &format!("game/{stem}/unreadable.txt"), &format!("{e:#}"))?;
        }
    }
    // The game's output as the launcher captured it (it also has what came before the session log opened).
    add_file(zip, &root.logs().join("game.log"), "game/output.log")
}

fn add_archive(zip: &mut Zip, archive: &Path, prefix: &str) -> Result<()> {
    let mut src = zip::ZipArchive::new(std::fs::File::open(archive)?)?;
    for i in 0..src.len() {
        let mut entry = src.by_index(i)?;
        let Some(name) = entry.enclosed_name().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        else {
            continue;
        };
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        let cut = bytes.len().saturating_sub(MAX_TEXT);
        add_text(zip, &format!("{prefix}/{name}"), &String::from_utf8_lossy(&bytes[cut..]))?;
    }
    Ok(())
}

fn add_launcher_logs(root: &Root, zip: &mut Zip) -> Result<()> {
    for f in crate::launcherlog::sessions(root).into_iter().take(LAUNCHER_SESSIONS + 1) {
        add_file(zip, &f, &format!("launcher/{}", file_name(&f)))?;
    }
    // The append-only files from before the session log, and the installer's.
    for name in ["installer.log", "launcher.log"] {
        add_file(zip, &root.logs().join(name), &format!("launcher/{name}"))?;
    }
    Ok(())
}

/// The newest `count` files with `ext` in `dir`; text ones are redacted, binary ones go as they are.
fn add_newest(zip: &mut Zip, dir: &Path, prefix: &str, ext: &str, count: usize, text: bool) -> Result<()> {
    for (_, f) in files(dir, ext).into_iter().rev().take(count) {
        let name = format!("{prefix}/{}", file_name(&f));
        if text {
            add_file(zip, &f, &name)?;
        } else {
            zip.start_file(name, options())?;
            std::io::copy(&mut std::fs::File::open(&f)?, zip)?;
        }
    }
    Ok(())
}

/// The files with `ext` in `dir`, oldest first.
fn files(dir: &Path, ext: &str) -> Vec<(std::time::SystemTime, PathBuf)> {
    let mut out: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && file_name(p).ends_with(ext))
        .filter_map(|p| Some((p.metadata().and_then(|m| m.modified()).ok()?, p)))
        .collect();
    out.sort();
    out
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The files in the mods folder, with the id and version of each Stein mod.
fn mods(root: &Root) -> String {
    let known = crate::stein::mod_paths(root);
    let mut lines: Vec<String> = std::fs::read_dir(root.mods())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .map(|p| match known.iter().find(|(_, (_, f))| f == &p) {
            Some((id, (version, _))) => format!("{}  ({id} {version})", file_name(&p)),
            None => file_name(&p),
        })
        .collect();
    lines.sort();
    let enabled = crate::settings::Settings::load(root).mods.join(", ");
    format!("Enabled in the launcher: {enabled}\n\n{}\n", lines.join("\n"))
}

/// The launcher settings without the account.
fn settings(root: &Root) -> String {
    let mut v = serde_json::to_value(crate::settings::Settings::load(root)).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.remove("account");
    }
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

fn system(root: &Root) -> String {
    let settings = crate::settings::Settings::load(root);
    let gpu: serde_json::Value = std::fs::read(root.dir().join("config").join("steinloader-gpu.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let gpu_text = |k: &str| gpu[k].as_str().unwrap_or("unknown").to_string();
    let session_header = std::fs::File::open(crate::console::dir(root).join("latest.log"))
        .ok()
        .and_then(|f| std::io::BufRead::lines(std::io::BufReader::new(f)).next()?.ok())
        .unwrap_or_else(|| "none".into());
    let last = std::fs::read_to_string(crate::launch::last_command_file(root)).unwrap_or_else(|_| "none".into());
    let components = crate::stein::components(root).map(|(b, l)| format!("Stein Bridge {b}, Loader {l}"));
    let rows = [
        ("Stein Client", crate::VERSION.to_string()),
        ("Report", chrono::Local::now().format("%Y-%m-%d %H:%M:%S %z").to_string()),
        ("OS", format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)),
        ("CPU threads", std::thread::available_parallelism().map(|n| n.to_string()).unwrap_or_else(|_| "?".into())),
        ("RAM", total_memory_mb().map(|m| format!("{m} MB")).unwrap_or_else(|| "unknown".into())),
        ("GPU", format!("{} / {}", gpu_text("vendor"), gpu_text("renderer"))),
        ("GPU driver", gpu_text("version")),
        ("Stein Loader", crate::stein::installed(root).map(|i| i.label()).unwrap_or_else(|| "not installed".into())),
        ("Components", components.unwrap_or_else(|| "unknown".into())),
        ("Java", crate::stein::java_version(root).unwrap_or_else(|| "not installed".into())),
        ("Java path", crate::stein::game_java(root).display().to_string()),
        ("Game memory", format!("{} GB", crate::launch::ram_gb(root))),
        ("Graphics API", crate::graphics::api(&settings).to_string()),
        ("Diagnostic mode", settings.diagnostic.to_string()),
        ("Test versions", settings.test_versions.to_string()),
        ("Portable", root.is_portable().to_string()),
        ("Folder", root.dir().display().to_string()),
        ("Game session", session_header),
    ];
    let mut out: String = rows.iter().map(|(k, v)| format!("{k}: {v}\n")).collect();
    out.push_str(&format!("\nLast game command line:\n{last}\n"));
    out
}

#[cfg(windows)]
fn total_memory_mb() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: the structure is zeroed with its length set, as the call requires.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0).then(|| status.ullTotalPhys >> 20)
}

#[cfg(target_os = "linux")]
fn total_memory_mb() -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kb: u64 =
        info.lines().find_map(|l| l.strip_prefix("MemTotal:"))?.trim().trim_end_matches("kB").trim().parse().ok()?;
    Some(kb >> 10)
}

#[cfg(target_os = "macos")]
fn total_memory_mb() -> Option<u64> {
    let out = std::process::Command::new("sysctl").args(["-n", "hw.memsize"]).output().ok()?;
    let bytes: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
    Some(bytes >> 20)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn total_memory_mb() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> String {
        let mut s = String::new();
        zip.by_name(name).unwrap().read_to_string(&mut s).unwrap();
        s
    }

    #[test]
    fn builds_a_redacted_report() {
        let d = std::env::temp_dir().join(format!("stein-report-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let root = Root::at(&d);
        let game = crate::console::dir(&root);
        std::fs::create_dir_all(game.join("jfr")).unwrap();
        std::fs::write(game.join("latest.log"), "--- session ---\n[auth] token: abc123 at C:\\Users\\Jo\\x\n").unwrap();
        std::fs::write(game.join("jfr").join("a.jfr"), b"FLR\0token: keep-binary").unwrap();
        {
            let mut w = zip::ZipWriter::new(std::fs::File::create(game.join("2026-12-18-1.zip")).unwrap());
            w.start_file("latest.log", SimpleFileOptions::default()).unwrap();
            w.write_all(b"mail a@b.com\n").unwrap();
            w.finish().unwrap();
        }
        std::fs::write(root.dir().join("options.txt"), "lang:pt_BR\n").unwrap();
        let mut s = crate::settings::Settings::default();
        s.account = Some("069a79f444e94726a5befca90e38aaf5".into());
        s.save(&root).unwrap();
        crate::launcherlog::info(&root, "hello");

        let path = build(&root).unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
        let current = entry(&mut zip, "game/current/latest.log");
        assert!(current.contains("token: <redacted>") && current.contains("C:\\Users\\<user>\\x"), "{current}");
        assert_eq!(entry(&mut zip, "game/2026-12-18-1/latest.log"), "mail <email>\n");
        let mut jfr = Vec::new();
        zip.by_name("jfr/a.jfr").unwrap().read_to_end(&mut jfr).unwrap();
        assert_eq!(jfr, b"FLR\0token: keep-binary");
        assert!(!entry(&mut zip, "settings.json").contains("069a79f4"));
        assert!(entry(&mut zip, "system.txt").contains("Stein Client"));
        assert!(entry(&mut zip, "launcher/latest.log").contains("hello"));
        assert_eq!(entry(&mut zip, "options.txt"), "lang:pt_BR\n");
        let _ = std::fs::remove_dir_all(&d);
    }
}
