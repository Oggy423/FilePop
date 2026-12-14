use std::path::Path;

use percent_encoding::percent_decode_str;
use tauri::ipc::{InvokeBody, Request};
use tauri_plugin_dialog::DialogExt;

/// Saves raw bytes sent by the web UI through a native "Save as" dialog.
///
/// Contract used by web/ (do not change without updating the web side):
/// - The body is the file content as raw bytes (Uint8Array / ArrayBuffer).
/// - The header `x-file-name` carries the suggested file name, URL-encoded.
/// - Returns `Some(path)` after the file is written, or `None` if the user cancelled.
///
/// `async` makes Tauri run this on its thread pool instead of the main thread.
/// `blocking_save_file` must not run on the main thread, or the app freezes.
#[tauri::command(async)]
fn save_file(request: Request<'_>, app: tauri::AppHandle) -> Result<Option<String>, String> {
    let bytes = match request.body() {
        InvokeBody::Raw(bytes) => bytes,
        InvokeBody::Json(_) => {
            return Err("save_file expects the file as raw bytes, not JSON".to_string());
        }
    };

    // Decode the suggested name, then keep only the last path component so the
    // suggestion can never point at another directory.
    let decoded = request
        .headers()
        .get("x-file-name")
        .and_then(|value| value.to_str().ok())
        .map(|raw| percent_decode_str(raw).decode_utf8_lossy().into_owned())
        .unwrap_or_default();
    let file_name = Path::new(&decoded)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("download")
        .to_string();

    let chosen = app
        .dialog()
        .file()
        .set_file_name(file_name)
        .blocking_save_file();
    let Some(file_path) = chosen else {
        return Ok(None);
    };

    let path = file_path.into_path().map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| format!("could not write {}: {e}", path.display()))?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![save_file])
        .run(tauri::generate_context!())
        .expect("error while running FilePop");
}
