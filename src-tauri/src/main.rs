//! Windows desktop entry point for the Ybud Tauri application.
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Starts the shared Ybud Tauri library.
fn main() {
    ybud_lib::run()
}
