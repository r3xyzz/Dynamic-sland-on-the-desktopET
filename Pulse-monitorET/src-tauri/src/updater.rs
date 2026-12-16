//! "Buscar actualizaciones" del menú de la bandeja.
//!
//! Cómo funciona:
//! 1. Descarga `latest.json` del último Release de GitHub (lo crea el workflow).
//! 2. Si trae una versión más nueva que la instalada, pregunta si actualizar.
//! 3. Descarga el instalador, revisa su firma con la clave pública de
//!    tauri.conf.json (así nadie puede colar un instalador falso) y lo ejecuta.
//!    El instalador cierra la app, la actualiza y la vuelve a abrir.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

/// Evita que dos clics seguidos abran dos búsquedas al mismo tiempo.
static CHECKING: AtomicBool = AtomicBool::new(false);

const TITLE: &str = "Pulse Monitor";

/// Busca una versión nueva en un hilo aparte, para no congelar el menú ni la isla.
pub fn check_for_updates(app: AppHandle) {
    if CHECKING.swap(true, Ordering::SeqCst) {
        return; // ya hay una búsqueda en curso
    }

    std::thread::spawn(move || {
        run(&app);
        set_tray_tooltip(&app, TITLE);
        CHECKING.store(false, Ordering::SeqCst);
    });
}

fn run(app: &AppHandle) {
    let current = app.package_info().version.to_string();
    set_tray_tooltip(app, "Pulse Monitor · buscando actualizaciones…");

    // `block_on` espera la tarea async aquí mismo; estamos en un hilo propio, así que no molesta
    let result = app
        .updater()
        .map_err(|e| e.to_string())
        .and_then(|updater| tauri::async_runtime::block_on(updater.check()).map_err(|e| e.to_string()));

    let update = match result {
        Ok(Some(update)) => update,
        Ok(None) => {
            show(app, MessageDialogKind::Info, &format!("Ya tienes la última versión (v{current})."));
            return;
        }
        Err(e) => {
            show(
                app,
                MessageDialogKind::Error,
                &format!("No se pudo buscar actualizaciones. Revisa tu conexión a internet.\n\nDetalle: {e}"),
            );
            return;
        }
    };

    let wants_update = app
        .dialog()
        .message(format!(
            "Hay una versión nueva: v{} (tienes v{current}).\n\n\
             ¿Descargarla e instalarla ahora? La app se cerrará un momento y se volverá a abrir actualizada.",
            update.version
        ))
        .title(TITLE)
        .kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom("Actualizar".into(), "Ahora no".into()))
        .blocking_show();

    if !wants_update {
        return;
    }

    set_tray_tooltip(app, &format!("Pulse Monitor · descargando v{}…", update.version));

    // En Windows, si todo sale bien el instalador cierra la app y nunca volvemos de aquí
    match tauri::async_runtime::block_on(update.download_and_install(|_, _| {}, || {})) {
        Ok(()) => app.restart(),
        Err(e) => show(
            app,
            MessageDialogKind::Error,
            &format!("No se pudo instalar la actualización.\n\nDetalle: {e}"),
        ),
    }
}

/// Muestra un mensaje y espera a que el usuario lo cierre.
fn show(app: &AppHandle, kind: MessageDialogKind, text: &str) {
    app.dialog().message(text).title(TITLE).kind(kind).blocking_show();
}

/// El texto que aparece al pasar el mouse por el ícono de la bandeja.
fn set_tray_tooltip(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(text));
    }
}
