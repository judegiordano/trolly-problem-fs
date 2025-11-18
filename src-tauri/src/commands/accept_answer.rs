use std::sync::Arc;
use tauri::State;

use crate::AppState;

pub async fn command(state: State<'_, Arc<AppState>>, answer_b64: String) -> Result<(), String> {
    let desc = serde_json::from_str(&answer_b64).map_err(|e| e.to_string())?;

    let guard = state.peer_connection.lock().await;
    if let Some(pc) = &*guard {
        pc.set_remote_description(desc)
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err("No peer connection".into())
    }
}
