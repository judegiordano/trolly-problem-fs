use anyhow::Result;
use std::sync::Arc;
use tauri::{State, Window};

use crate::state::AppState;

mod commands;
mod rtc;
mod state;

use crate::commands::*;

#[tauri::command(rename_all = "snake_case")]
async fn create_room() -> String {
    uuid7::uuid7().to_string()
}

#[tauri::command(rename_all = "snake_case")]
async fn create_offer(window: Window, state: State<'_, Arc<AppState>>) -> Result<String, String> {
    create_offer::command(window, state).await
}

#[tauri::command(rename_all = "snake_case")]
async fn accept_offer(
    window: Window,
    state: State<'_, Arc<AppState>>,
    offer_b64: String,
) -> Result<String, String> {
    accept_offer::command(window, state, offer_b64).await
}

#[tauri::command(rename_all = "snake_case")]
async fn send_message(state: State<'_, Arc<AppState>>, text: String) -> Result<(), String> {
    send_message::command(state, text).await
}

#[tauri::command(rename_all = "snake_case")]
async fn accept_answer(state: State<'_, Arc<AppState>>, answer_b64: String) -> Result<(), String> {
    accept_answer::command(state, answer_b64).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = AppState::default();

    tauri::Builder::default()
        .manage(Arc::new(state))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            create_room,
            create_offer,
            accept_offer,
            accept_answer,
            send_message
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
