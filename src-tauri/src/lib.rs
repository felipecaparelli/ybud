//! Ybud Tauri entry points for the M2 local foundation.
mod import;
mod persistence;
mod synthetic_accounts;

#[tauri::command]
/// Validates the in-memory SQLite migration boundary used by the foundation smoke check.
fn health_check() -> Result<&'static str, String> {
    persistence::check().map_err(|error| format!("SQLite foundation check failed: {error}"))?;
    Ok("Ybud foundation is ready")
}

#[tauri::command]
fn list_synthetic_accounts() -> Result<Vec<synthetic_accounts::SyntheticAccount>, String> {
    synthetic_accounts::available().map_err(|_| "Synthetic accounts are unavailable.".to_string())
}

#[tauri::command]
fn parse_statement_batch(
    state: tauri::State<'_, import::ImportSession>,
    account_id: String,
    files: Vec<import::StatementFile>,
) -> Result<import::ImportPreview, String> {
    state.parse(account_id, files)
}

#[tauri::command]
fn update_statement_mapping(
    state: tauri::State<'_, import::ImportSession>,
    update: import::MappingUpdate,
) -> Result<import::ImportPreview, String> {
    state.update_mapping(update)
}

#[tauri::command]
fn save_staged_batch(
    state: tauri::State<'_, import::ImportSession>,
    decisions: Vec<import::DuplicateDecision>,
) -> Result<import::SaveResult, String> {
    state.save(decisions)
}

#[tauri::command]
fn cancel_staged_batch(state: tauri::State<'_, import::ImportSession>) -> Result<(), String> {
    state.cancel()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(import::ImportSession::default())
        .invoke_handler(tauri::generate_handler![
            health_check,
            list_synthetic_accounts,
            parse_statement_batch,
            update_statement_mapping,
            save_staged_batch,
            cancel_staged_batch
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
