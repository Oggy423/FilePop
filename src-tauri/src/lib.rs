use std::path::Path;

use base64::prelude::{Engine as _, BASE64_STANDARD};
use percent_encoding::percent_decode_str;
use serde::Serialize;
use tauri::ipc::{InvokeBody, Request};
#[cfg(any(desktop, target_os = "ios"))]
use tauri_plugin_dialog::DialogExt;
#[cfg(target_os = "android")]
use tauri_plugin_android_fs::AndroidFsExt;

/// One file the user picked, as the web UI receives it.
#[derive(Serialize)]
struct PickedFile {
    name: String,
    /// The file's bytes, base64 encoded. The web UI decodes them back into a File.
    data: String,
}

/// Saves raw bytes sent by the web UI through a native "Save as" flow.
///
/// Contract used by web/ (do not change without updating the web side):
/// - The body is the file content as raw bytes (Uint8Array / ArrayBuffer).
/// - The header `x-file-name` carries the suggested file name, URL-encoded.
/// - Returns `Some(location)` after the file is written, or `None` if the user cancelled.
///
/// On desktop `blocking_save_file` must not run on the main thread, or the app freezes.
/// `#[tauri::command(async)]` runs this function on Tauri's thread pool.
#[tauri::command(async)]
fn save_file(request: Request<'_>, app: tauri::AppHandle) -> Result<Option<String>, String> {
    let bytes = match request.body() {
        InvokeBody::Raw(bytes) => bytes,
        InvokeBody::Json(_) => {
            return Err("save_file expects the file as raw bytes, not JSON".to_string());
        }
    };
    save_bytes(&app, &suggested_name(&request), bytes)
}

/// Shows the system file picker and returns the chosen files, read into memory.
/// An empty list means the user cancelled.
#[tauri::command(async)]
fn pick_files(app: tauri::AppHandle) -> Result<Vec<PickedFile>, String> {
    let files = pick_bytes(&app)?;
    Ok(files
        .into_iter()
        .map(|(name, bytes)| PickedFile {
            name,
            data: BASE64_STANDARD.encode(bytes),
        })
        .collect())
}

/// Decodes the suggested file name from the `x-file-name` header.
/// Only the last path component is kept, so the suggestion can never point at another folder.
fn suggested_name(request: &Request<'_>) -> String {
    let decoded = request
        .headers()
        .get("x-file-name")
        .and_then(|value| value.to_str().ok())
        .map(|raw| percent_decode_str(raw).decode_utf8_lossy().into_owned())
        .unwrap_or_default();
    Path::new(&decoded)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("download")
        .to_string()
}

// ---- Desktop (Windows, Linux, macOS): native dialogs and plain file access. ----

#[cfg(desktop)]
fn save_bytes(
    app: &tauri::AppHandle,
    file_name: &str,
    bytes: &[u8],
) -> Result<Option<String>, String> {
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

// ---- iPhone and iPad: the dialog plugin opens files; saving is not supported yet. ----

#[cfg(any(desktop, target_os = "ios"))]
fn pick_bytes(app: &tauri::AppHandle) -> Result<Vec<(String, Vec<u8>)>, String> {
    let Some(picked) = app.dialog().file().blocking_pick_files() else {
        return Ok(Vec::new());
    };
    picked
        .into_iter()
        .map(|file_path| -> Result<(String, Vec<u8>), String> {
            let path = file_path.into_path().map_err(|e| e.to_string())?;
            let bytes = std::fs::read(&path)
                .map_err(|e| format!("could not read {}: {e}", path.display()))?;
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("file")
                .to_string();
            Ok((name, bytes))
        })
        .collect()
}

#[cfg(target_os = "ios")]
fn save_bytes(
    _app: &tauri::AppHandle,
    _file_name: &str,
    _bytes: &[u8],
) -> Result<Option<String>, String> {
    // The dialog plugin's iOS save hands back a placeholder file that the app must fill
    // through a security-scoped URL, which this app does not handle yet. Fail loudly
    // instead of leaving an empty file behind.
    Err("Saving files is not supported on iPhone and iPad yet.".to_string())
}

// ---- Android: the Storage Access Framework picks and creates files. ----

#[cfg(target_os = "android")]
fn save_bytes(
    app: &tauri::AppHandle,
    file_name: &str,
    bytes: &[u8],
) -> Result<Option<String>, String> {
    tauri::async_runtime::block_on(async {
        let fs = app.android_fs_async();
        let chosen = fs
            .picker()
            .save_file(None, file_name, None, false)
            .await
            .map_err(|e| e.to_string())?;
        let Some(uri) = chosen else {
            return Ok(None);
        };
        fs.write(&uri, bytes).await.map_err(|e| e.to_string())?;
        Ok(Some(uri.uri))
    })
}

#[cfg(target_os = "android")]
fn pick_bytes(app: &tauri::AppHandle) -> Result<Vec<(String, Vec<u8>)>, String> {
    tauri::async_runtime::block_on(async {
        let fs = app.android_fs_async();
        // "*/*" lets the user open any type FilePop can read, like the browser file input.
        let uris = fs
            .picker()
            .pick_files(None, &["*/*"], false)
            .await
            .map_err(|e| e.to_string())?;
        let mut files = Vec::with_capacity(uris.len());
        for uri in uris {
            let name = fs.get_name_or_last_path_segment(&uri).await;
            let bytes = fs.read(&uri).await.map_err(|e| e.to_string())?;
            files.push((name, bytes));
        }
        Ok(files)
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());

    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri_plugin_android_fs::init());

    builder
        .invoke_handler(tauri::generate_handler![save_file, pick_files])
        .run(tauri::generate_context!())
        .expect("error while running FilePop");
}
