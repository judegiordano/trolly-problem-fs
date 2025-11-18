use std::sync::Arc;

use tauri::State;

use crate::AppState;

pub async fn command(state: State<'_, Arc<AppState>>, text: String) -> Result<(), String> {
    let chan_guard = state.chat_data_channel.lock().await;

    if let Some(dc) = &*chan_guard {
        dc.send_text(text).await.map_err(|e| e.to_string())?;
        return Ok(());
    } else {
        return Err("No data channel available".into());
    }
}
