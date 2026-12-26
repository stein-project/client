/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The commands behind the Console and Benchmark screens and the report: reading the game's session log, following the
//! benchmark's status file, and packing the report. The work lives in `stein-core` ([`stein_core::console`],
//! [`stein_core::bench`], [`stein_core::report`]); this only exposes it to the interface.

use std::path::Path;

use stein_core::lang::pick;
use tauri::State;

use crate::{err, App, Res};

/// The game's session log after `offset` (the interface polls it while the Console is open).
#[tauri::command]
pub fn console_read(app: State<'_, App>, id: String, offset: u64) -> stein_core::console::Chunk {
    stein_core::console::read(&app.root, &id, offset)
}

/// The archived game sessions, newest first.
#[tauri::command]
pub fn console_sessions(app: State<'_, App>) -> Vec<stein_core::console::Session> {
    stein_core::console::sessions(&app.root)
}

/// The log of an archived session.
#[tauri::command]
pub fn console_session(app: State<'_, App>, name: String) -> Res<Vec<String>> {
    stein_core::console::read_archived(&app.root, &name).map_err(|e| format!("{e:#}"))
}

/// The benchmark's status (the game's `bench-status.json`).
#[tauri::command]
pub fn bench_status(app: State<'_, App>) -> stein_core::bench::View {
    stein_core::bench::status(&app.root)
}

/// Ends the game process the benchmark runs in now.
#[tauri::command]
pub fn bench_cancel(app: State<'_, App>) -> Res<()> {
    stein_core::bench::cancel(&app.root).map_err(|e| {
        stein_core::launcherlog::error(&app.root, &format!("cancelling the benchmark: {e:#}"));
        format!(
            "{}\n{e:#}",
            pick(
                "Não foi possível fechar o jogo do benchmark.",
                "Could not close the benchmark's game.",
                "No se pudo cerrar el juego del benchmark.",
            )
        )
    })
}

/// Shows the benchmark's final report in the file manager (the path the game wrote, only inside the game folder).
#[tauri::command]
pub fn bench_open_report(app: State<'_, App>) -> Res<()> {
    let report = stein_core::bench::status(&app.root).status.and_then(|s| s.report);
    let path = report.map(std::path::PathBuf::from).filter(|p| p.starts_with(app.root.dir()) && p.exists());
    match path {
        Some(p) => reveal(&p),
        None => open::that_detached(stein_core::console::dir(&app.root)).map_err(err),
    }
}

/// Builds the report zip and shows it in the file manager.
#[tauri::command]
pub async fn make_report(app: State<'_, App>) -> Res<String> {
    let root = app.root.clone();
    let built = tauri::async_runtime::spawn_blocking(move || stein_core::report::build(&root)).await.map_err(err)?;
    let path = built.map_err(|e| stein_core::friendly::logged(&app.root, "launcher.log", &e))?;
    let _ = reveal(&path);
    Ok(path.to_string_lossy().into_owned())
}

/// Opens the file manager with the file selected (on Linux, its folder: there is no common way to select).
fn reveal(path: &Path) -> Res<()> {
    #[cfg(windows)]
    {
        // Explorer wants `/select,` and the path as one argument; its exit code is 1 even when it works.
        use std::os::windows::process::CommandExt;
        let arg = format!("/select,\"{}\"", path.display());
        std::process::Command::new("explorer").raw_arg(&arg).spawn().map(|_| ()).map_err(err)
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg("-R").arg(path).spawn().map(|_| ()).map_err(err)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        open::that_detached(path.parent().unwrap_or(path)).map_err(err)
    }
}
