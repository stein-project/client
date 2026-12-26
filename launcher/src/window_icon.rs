/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The window's icon at the exact sizes Windows shows. Tauri gives the window only the 256 px image and Windows
//! shrinks it badly for the taskbar; the executable's .ico has every size drawn on its own, so they are loaded
//! from there, for the scale of the monitor the window is on.

use tauri::{Runtime, WebviewWindow};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, SM_CXICON, SM_CXSMICON, WM_SETICON,
};

/// The id tauri-winres gives the executable's icon.
const ICON_RESOURCE: usize = 32512;

/// Sets both icons of the window. Must run on the thread that owns it.
pub fn apply<R: Runtime>(window: &WebviewWindow<R>) {
    let Ok(hwnd) = window.hwnd() else { return };
    let hwnd = hwnd.0 as _;
    for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
        // SAFETY: plain Win32 calls on our own window and executable. A missing icon returns null and is skipped.
        // The icon stays loaded for as long as the window uses it, which is the life of the process.
        unsafe {
            let size = GetSystemMetricsForDpi(metric, GetDpiForWindow(hwnd));
            let module = GetModuleHandleW(std::ptr::null());
            let icon = LoadImageW(module, ICON_RESOURCE as *const u16, IMAGE_ICON, size, size, LR_DEFAULTCOLOR);
            if !icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, kind as usize, icon as isize);
            }
        }
    }
}
