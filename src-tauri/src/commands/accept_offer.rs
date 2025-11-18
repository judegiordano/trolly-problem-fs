use std::sync::Arc;
use tauri::{Emitter, State, Window};

use crate::{
    rtc::{accept_remote_offer, Rtc},
    AppState,
};

pub async fn command(
    window: Window,
    state: State<'_, Arc<AppState>>,
    offer_b64: String,
) -> Result<String, String> {
    let remote_desc = serde_json::from_str(&offer_b64).map_err(|e| e.to_string())?;

    let rtc = Rtc::new().await.map_err(|e| e.to_string())?;
    let peer_connection = rtc.peer_connection;

    let state_clone = state.inner().clone();

    peer_connection.on_data_channel(Box::new(move |dc| {
        let w = window.clone();
        let state_clone2 = state_clone.clone();
        let dc_clone = dc.clone();

        Box::pin(async move {
            let label = dc.label();
            println!("DATA CHANNEL: {label}");
            match label {
                "chat" => {
                    {
                        let mut chan = state_clone2.chat_data_channel.lock().await;
                        *chan = Some(dc_clone.clone());
                    }
                    dc_clone.on_message(Box::new(move |msg| {
                        let w = w.clone();
                        Box::pin(async move {
                            let text = String::from_utf8_lossy(&msg.data).to_string();
                            let _ = w.emit("webrtc-message", text);
                        })
                    }));
                }
                _ => todo!(),
            }
        })
    }));

    let local = accept_remote_offer(&peer_connection, remote_desc)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("No local description")?;
    let sdp_json = serde_json::to_string(&local).map_err(|e| e.to_string())?;

    {
        let mut guard = state.peer_connection.lock().await;
        *guard = Some(peer_connection);
    }
    Ok(sdp_json)
}
