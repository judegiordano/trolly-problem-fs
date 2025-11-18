use std::sync::Arc;

use tokio::sync::Mutex;
use webrtc::{data_channel::RTCDataChannel, peer_connection::RTCPeerConnection};

#[derive(Default)]
pub struct AppState {
    pub peer_connection: Arc<Mutex<Option<RTCPeerConnection>>>,
    pub chat_data_channel: Mutex<Option<Arc<RTCDataChannel>>>,
}
