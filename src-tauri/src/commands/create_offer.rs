use std::sync::Arc;
use tauri::{Emitter, State, Window};
use webrtc::data_channel::data_channel_init::RTCDataChannelInit;

use crate::{
    rtc::{build_local_offer, Rtc},
    AppState,
};

pub async fn command(window: Window, state: State<'_, Arc<AppState>>) -> Result<String, String> {
    let rtc = Rtc::new().await.map_err(|e| e.to_string())?;
    let peer_connection = rtc.peer_connection;

    let dc_init = RTCDataChannelInit {
        ..Default::default()
    };
    let chat_data_channel = peer_connection
        .create_data_channel("chat", Some(dc_init))
        .await
        .map_err(|e| e.to_string())?;

    {
        let mut chan = state.chat_data_channel.lock().await;
        *chan = Some(chat_data_channel.clone());
    }

    let win_clone = window.clone();

    chat_data_channel.on_message(Box::new(move |msg| {
        let win = win_clone.clone();
        Box::pin(async move {
            let text = match msg.data {
                bytes => String::from_utf8_lossy(&bytes).to_string(),
            };
            let _ = win.emit("webrtc-message", text);
        })
    }));

    let win_clone2 = window.clone();
    chat_data_channel.on_open(Box::new(move || {
        let w = win_clone2.clone();
        Box::pin(async move {
            let _ = w.emit("webrtc-status", "datachannel-open");
        })
    }));

    let local = build_local_offer(&peer_connection)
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
