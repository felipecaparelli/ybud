//! Ybud Tauri entry points for the M2 local foundation.
mod persistence;

#[tauri::command]
/// Validates the in-memory SQLite migration boundary used by the foundation smoke check.
fn health_check() -> Result<&'static str, String> {
    persistence::check().map_err(|error| format!("SQLite foundation check failed: {error}"))?;
    Ok("Ybud foundation is ready")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![health_check])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
