// ws_client.rs — Lightweight WebSocket client for LAN classroom monitoring
// Connects to admin server, sends screen frames, receives commands

use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
use tokio::time::{sleep, Duration};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use tauri::Emitter;

use crate::screen_capture;

/// Connection status
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub enum WsStatus {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
}

impl std::fmt::Display for WsStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WsStatus::Disconnected => write!(f, "disconnected"),
            WsStatus::Connecting => write!(f, "connecting"),
            WsStatus::Connected => write!(f, "connected"),
            WsStatus::Reconnecting => write!(f, "reconnecting"),
        }
    }
}

/// Client registration info
#[derive(Debug, Clone, serde::Serialize)]
pub struct ClientInfo {
    pub pc_name: String,
    pub ip_address: String,
    pub machine_code: String,
}

/// Outbound message types from frontend to WS
#[derive(Debug)]
pub enum OutboundMsg {
    Chat(String),
    File { filename: String, data: Vec<u8> },
    Stop,
}

/// Shared state for the WS client
pub struct WsState {
    pub status: WsStatus,
    pub client_info: Option<ClientInfo>,
    pub sender: Option<mpsc::Sender<OutboundMsg>>,
    pub is_running: bool,
    pub shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl WsState {
    pub fn new() -> Self {
        Self {
            status: WsStatus::Disconnected,
            client_info: None,
            sender: None,
            is_running: false,
            shutdown_tx: None,
        }
    }
}

/// Protocol byte markers for binary messages
const MARKER_CLIENT_FRAME: u8 = 0x01;
const MARKER_TEACHER_FRAME: u8 = 0x02;
const MARKER_CLIENT_FILE: u8 = 0x03;
const MARKER_TEACHER_FILE: u8 = 0x04;

/// Start the WebSocket monitoring loop
/// This runs as a background task managed by Tauri
pub async fn start_ws_loop(
    ws_url: String,
    client_info: ClientInfo,
    state: Arc<Mutex<WsState>>,
    app_handle: tauri::AppHandle,
    mut shutdown_rx: tokio::sync::oneshot::Receiver<()>,
) {
    let mut backoff_secs: u64 = 1;

    loop {
        // Check if we should stop
        {
            let s = state.lock().await;
            if !s.is_running {
                break;
            }
        }

        // Update status
        {
            let mut s = state.lock().await;
            s.status = if backoff_secs > 1 {
                WsStatus::Reconnecting
            } else {
                WsStatus::Connecting
            };
        }
        let _ = app_handle.emit("ws:status-changed", serde_json::json!({
            "status": if backoff_secs > 1 { "reconnecting" } else { "connecting" }
        }));

        // Try to connect
        match tokio_tungstenite::connect_async(&ws_url).await {
            Ok((ws_stream, _)) => {
                backoff_secs = 1; // Reset backoff on successful connect

                let (mut write, mut read) = ws_stream.split();

                // Create channel for outbound messages
                let (tx, mut rx) = mpsc::channel::<OutboundMsg>(32);

                // Update state
                {
                    let mut s = state.lock().await;
                    s.status = WsStatus::Connected;
                    s.sender = Some(tx.clone());
                }
                let _ = app_handle.emit("ws:status-changed", serde_json::json!({
                    "status": "connected"
                }));

                // Send registration message
                let reg_msg = serde_json::json!({
                    "t": "reg",
                    "pc": client_info.pc_name,
                    "ip": client_info.ip_address,
                    "mc": client_info.machine_code
                });
                if let Err(e) = write.send(Message::Text(reg_msg.to_string().into())).await {
                    eprintln!("[ws_client] Failed to send registration: {}", e);
                    continue;
                }

                // Spawn screen capture sender task
                let tx_capture = tx.clone();
                let state_capture = state.clone();
                let capture_handle = tokio::spawn(async move {
                    loop {
                        // Check if still running
                        {
                            let s = state_capture.lock().await;
                            if !s.is_running || s.status != WsStatus::Connected {
                                break;
                            }
                        }

                        // Capture screen
                        match screen_capture::capture_jpeg(30) {
                            Ok(jpeg_data) => {
                                // Build binary message: [0x01] + JPEG bytes
                                let mut frame_msg = Vec::with_capacity(1 + jpeg_data.len());
                                frame_msg.push(MARKER_CLIENT_FRAME);
                                frame_msg.extend_from_slice(&jpeg_data);

                                // Send via the outbound channel
                                if tx_capture.send(OutboundMsg::Chat(String::new())).await.is_err() {
                                    break;
                                }
                                // We need to send binary directly — use a separate approach
                                // Actually, let's handle frame sending inline
                                drop(frame_msg); // We'll handle this differently
                            }
                            Err(e) => {
                                eprintln!("[ws_client] Screen capture failed: {}", e);
                            }
                        }

                        sleep(Duration::from_millis(1000)).await;
                    }
                });

                // We need a different approach: use a single write task
                // that handles both screen frames and outbound messages
                drop(capture_handle); // Cancel the above — redesign below

                // Combined write loop: captures screen + handles outbound messages
                let app_write = app_handle.clone();
                let client_info_clone = client_info.clone();
                let _ = client_info_clone; // suppress warning
                let _ = app_write;

                let write_state = state.clone();
                let write_handle = tokio::spawn(async move {
                    let mut interval = tokio::time::interval(Duration::from_millis(1000));
                    loop {
                        tokio::select! {
                            _ = interval.tick() => {
                                // Check if still connected
                                {
                                    let s = write_state.lock().await;
                                    if !s.is_running || s.status != WsStatus::Connected {
                                        break;
                                    }
                                }

                                // Capture and send screen frame
                                match screen_capture::capture_jpeg(30) {
                                    Ok(jpeg_data) => {
                                        let mut frame_msg = Vec::with_capacity(1 + jpeg_data.len());
                                        frame_msg.push(MARKER_CLIENT_FRAME);
                                        frame_msg.extend_from_slice(&jpeg_data);
                                        if let Err(e) = write.send(Message::Binary(frame_msg.into())).await {
                                            eprintln!("[ws_client] Failed to send frame: {}", e);
                                            break;
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("[ws_client] Capture failed: {}", e);
                                    }
                                }
                            }
                            msg = rx.recv() => {
                                match msg {
                                    Some(OutboundMsg::Chat(text)) => {
                                        if text.is_empty() { continue; }
                                        let chat_msg = serde_json::json!({
                                            "t": "chat",
                                            "text": text
                                        });
                                        if let Err(e) = write.send(Message::Text(chat_msg.to_string().into())).await {
                                            eprintln!("[ws_client] Failed to send chat: {}", e);
                                            break;
                                        }
                                    }
                                    Some(OutboundMsg::File { filename, data }) => {
                                        // Binary: [0x03] + filename + \0 + file bytes
                                        let mut file_msg = Vec::with_capacity(1 + filename.len() + 1 + data.len());
                                        file_msg.push(MARKER_CLIENT_FILE);
                                        file_msg.extend_from_slice(filename.as_bytes());
                                        file_msg.push(0);
                                        file_msg.extend_from_slice(&data);
                                        if let Err(e) = write.send(Message::Binary(file_msg.into())).await {
                                            eprintln!("[ws_client] Failed to send file: {}", e);
                                            break;
                                        }
                                    }
                                    Some(OutboundMsg::Stop) | None => {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                });

                // Read loop: handle incoming messages from server
                let mut shutdown_triggered = false;
                loop {
                    tokio::select! {
                        msg_result = read.next() => {
                            match msg_result {
                                Some(Ok(Message::Text(text))) => {
                                    handle_text_message(&text, &state, &app_handle).await;
                                }
                                Some(Ok(Message::Binary(data))) => {
                                    handle_binary_message(&data, &app_handle).await;
                                }
                                Some(Ok(Message::Close(_))) => {
                                    eprintln!("[ws_client] Server closed connection");
                                    break;
                                }
                                Some(Ok(Message::Ping(_))) => {}
                                Some(Ok(_)) => {}
                                Some(Err(e)) => {
                                    eprintln!("[ws_client] Read error: {}", e);
                                    break;
                                }
                                None => {
                                    eprintln!("[ws_client] Connection closed by remote");
                                    break;
                                }
                            }
                        }
                        _ = &mut shutdown_rx => {
                            println!("[ws_client] Shutdown signal received, terminating connection");
                            shutdown_triggered = true;
                            break;
                        }
                    }
                }

                // Connection lost — cleanup
                write_handle.abort();
                {
                    let mut s = state.lock().await;
                    s.sender = None;
                    s.status = WsStatus::Disconnected;
                }
                let _ = app_handle.emit("ws:status-changed", serde_json::json!({
                    "status": "disconnected"
                }));
                let _ = app_handle.emit("ws:screen-share-stopped", serde_json::json!({}));

                if shutdown_triggered {
                    break;
                }
            }
            Err(e) => {
                eprintln!("[ws_client] Connection failed: {} (retry in {}s)", e, backoff_secs);
            }
        }

        // Check if we should stop before retrying
        {
            let s = state.lock().await;
            if !s.is_running {
                break;
            }
        }

        // Exponential backoff
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(backoff_secs)) => {}
            _ = &mut shutdown_rx => {
                break;
            }
        }
        backoff_secs = (backoff_secs * 2).min(30);
    }

    // Final cleanup
    {
        let mut s = state.lock().await;
        s.status = WsStatus::Disconnected;
        s.sender = None;
        s.is_running = false;
    }
    let _ = app_handle.emit("ws:status-changed", serde_json::json!({
        "status": "disconnected"
    }));
}

/// Handle incoming text (JSON) messages from the server
async fn handle_text_message(
    text: &str,
    state: &Arc<Mutex<WsState>>,
    app: &tauri::AppHandle,
) {
    let parsed: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[ws_client] Invalid JSON from server: {}", e);
            return;
        }
    };

    let msg_type = parsed.get("t").and_then(|v| v.as_str()).unwrap_or("");

    match msg_type {
        "chat" => {
            let from = parsed.get("from").and_then(|v| v.as_str()).unwrap_or("Teacher");
            let text_content = parsed.get("text").and_then(|v| v.as_str()).unwrap_or("");
            let _ = app.emit("ws:chat-received", serde_json::json!({
                "from": from,
                "text": text_content
            }));
        }
        "cmd" => {
            let action = parsed.get("action").and_then(|v| v.as_str()).unwrap_or("");
            handle_admin_command(action, &parsed, state, app).await;
        }
        "screen_share_start" => {
            let _ = app.emit("ws:screen-share-started", serde_json::json!({}));
        }
        "screen_share_stop" => {
            let _ = app.emit("ws:screen-share-stopped", serde_json::json!({}));
        }
        "sync:wake" => {
            let _ = app.emit("sync:wake", serde_json::json!({}));
        }
        "remote_input" => {
            let kind = parsed.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let x = parsed.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y = parsed.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let button = parsed.get("button").and_then(|v| v.as_i64()).unwrap_or(0);
            let delta_y = parsed.get("deltaY").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let key = parsed.get("key").and_then(|v| v.as_str()).unwrap_or("");
            let ctrl = parsed.get("ctrl").and_then(|v| v.as_bool()).unwrap_or(false);
            let alt = parsed.get("alt").and_then(|v| v.as_bool()).unwrap_or(false);
            crate::admin_commands::inject_remote_input(kind, x, y, button, delta_y, key, ctrl, alt);
        }
        _ => {
            eprintln!("[ws_client] Unknown message type: {}", msg_type);
        }
    }
}

/// Handle incoming binary messages from the server
async fn handle_binary_message(
    data: &[u8],
    app: &tauri::AppHandle,
) {
    if data.is_empty() {
        return;
    }

    let marker = data[0];
    let payload = &data[1..];

    match marker {
        MARKER_TEACHER_FRAME => {
            // Teacher's screen frame — send as base64 data URL to frontend
            let b64 = BASE64.encode(payload);
            let data_url = format!("data:image/jpeg;base64,{}", b64);
            let _ = app.emit("ws:teacher-frame", serde_json::json!({
                "data": data_url
            }));
        }
        MARKER_TEACHER_FILE => {
            // Teacher file: filename\0 + file bytes
            if let Some(null_pos) = payload.iter().position(|&b| b == 0) {
                let filename = String::from_utf8_lossy(&payload[..null_pos]).to_string();
                let file_data = &payload[null_pos + 1..];

                // Save to temp directory
                let temp_dir = std::env::temp_dir().join("cims-pro-files");
                let _ = std::fs::create_dir_all(&temp_dir);
                let file_path = temp_dir.join(&filename);

                match std::fs::write(&file_path, file_data) {
                    Ok(_) => {
                        let _ = app.emit("ws:file-received", serde_json::json!({
                            "filename": filename,
                            "path": file_path.to_string_lossy(),
                            "size": file_data.len()
                        }));
                    }
                    Err(e) => {
                        eprintln!("[ws_client] Failed to save file '{}': {}", filename, e);
                    }
                }
            }
        }
        _ => {
            eprintln!("[ws_client] Unknown binary marker: 0x{:02X}", marker);
        }
    }
}

/// Execute admin commands received from the server
async fn handle_admin_command(
    action: &str,
    parsed: &serde_json::Value,
    state: &Arc<Mutex<WsState>>,
    app: &tauri::AppHandle,
) {
    match action {
        "kill_process" => {
            if let Some(pid) = parsed.get("pid").and_then(|v| v.as_u64()) {
                let result = crate::admin_commands::kill_process(pid as u32);
                let _ = app.emit("ws:admin-command", serde_json::json!({
                    "action": "kill_process",
                    "pid": pid,
                    "result": result.unwrap_or_else(|e| e)
                }));
            }
        }
        "shutdown" => {
            let _ = app.emit("ws:admin-command", serde_json::json!({
                "action": "shutdown",
                "message": "Admin is shutting down this PC in 5 seconds..."
            }));
            // Small delay so the notification can show
            sleep(Duration::from_millis(500)).await;
            let _ = crate::admin_commands::shutdown_pc();
        }
        "restart_app" => {
            let _ = app.emit("ws:admin-command", serde_json::json!({
                "action": "restart_app",
                "message": "Admin is restarting the application..."
            }));
            sleep(Duration::from_millis(500)).await;
            match crate::admin_commands::restart_app() {
                Ok(_) => {
                    // Exit current instance after spawning new one
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("[ws_client] Restart failed: {}", e);
                }
            }
        }
        "logout" => {
            // Stop monitoring and signal frontend to logout
            {
                let mut s = state.lock().await;
                s.is_running = false;
            }
            let _ = app.emit("ws:admin-command", serde_json::json!({
                "action": "logout",
                "message": "Admin has logged you out"
            }));
        }
        _ => {
            eprintln!("[ws_client] Unknown command: {}", action);
        }
    }
}
