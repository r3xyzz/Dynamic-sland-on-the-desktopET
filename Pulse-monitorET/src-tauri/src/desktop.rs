//! Modo isla "Escritorio": la isla se queda pegada al escritorio, detrás de las demás ventanas.
//!
//! Para Windows el escritorio es una ventana más, casi siempre al fondo de todas. Pero con
//! Win+D ("Mostrar escritorio") pasa adelante y taparía a la isla. Por eso no basta con
//! mandarla al fondo: la ponemos siempre justo encima del escritorio, esté donde esté.

#[cfg(not(windows))]
use tauri::WebviewWindow;

#[cfg(windows)]
pub use win::{is_uncovered, stay_on_desktop};

#[cfg(windows)]
mod win {
    use std::ptr::null_mut;

    use tauri::WebviewWindow;
    use windows_sys::Win32::Foundation::{HWND, POINT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, GA_ROOT, GW_HWNDPREV, GetAncestor, GetWindow, SWP_ASYNCWINDOWPOS,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, WindowFromPoint,
    };
    use windows_sys::w;

    /// La ventana del escritorio: la que contiene los íconos. Según la versión de Windows
    /// es "Progman" o una de las "WorkerW".
    fn desktop_window() -> Option<HWND> {
        let has_icons =
            |window: HWND| unsafe { !FindWindowExW(window, null_mut(), w!("SHELLDLL_DefView"), std::ptr::null()).is_null() };

        let progman = unsafe { FindWindowW(w!("Progman"), std::ptr::null()) };
        if !progman.is_null() && has_icons(progman) {
            return Some(progman);
        }
        let mut worker = null_mut();
        loop {
            worker = unsafe { FindWindowExW(null_mut(), worker, w!("WorkerW"), std::ptr::null()) };
            if worker.is_null() {
                return (!progman.is_null()).then_some(progman);
            }
            if has_icons(worker) {
                return Some(worker);
            }
        }
    }

    /// Deja la isla justo encima del escritorio. Si ya está ahí no hace nada.
    pub fn stay_on_desktop(island: &WebviewWindow) -> tauri::Result<()> {
        let island: HWND = island.hwnd()?.0;
        let Some(desktop) = desktop_window() else { return Ok(()) };

        unsafe {
            let above_desktop = GetWindow(desktop, GW_HWNDPREV);
            if above_desktop != island {
                // "Debajo de la que está encima del escritorio" = justo encima del escritorio
                let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
                SetWindowPos(island, above_desktop, 0, 0, 0, 0, flags);
            }
        }
        Ok(())
    }

    /// ¿Se ve la isla en alguno de estos puntos de la pantalla, o la tapan otras ventanas?
    pub fn is_uncovered(island: &WebviewWindow, points: &[(i32, i32)]) -> tauri::Result<bool> {
        let island: HWND = island.hwnd()?.0;
        let desktop = desktop_window().unwrap_or(null_mut());
        Ok(points.iter().any(|&(x, y)| {
            // La isla deja pasar los clics, así que aquí aparece lo que hay detrás: si es
            // el escritorio (o la propia isla), no hay nada tapándola
            let window = unsafe { WindowFromPoint(POINT { x, y }) };
            if window.is_null() {
                return true;
            }
            let root = unsafe { GetAncestor(window, GA_ROOT) };
            root == desktop || root == island
        }))
    }
}

#[cfg(not(windows))]
pub fn stay_on_desktop(_island: &WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

#[cfg(not(windows))]
pub fn is_uncovered(_island: &WebviewWindow, _points: &[(i32, i32)]) -> tauri::Result<bool> {
    Ok(true)
}
