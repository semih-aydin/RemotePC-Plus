#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_detector;
mod monitor_manager;
mod network;
mod tray;
mod win32;

use app_detector::AppDetector;
use axum::body::Bytes;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Query, State};
use axum::http::{HeaderValue, StatusCode, Uri, header};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{any, get, post};
use axum::{Router, serve::ListenerExt};
use base64::Engine;
use monitor_manager::{MonitorManager, Settings};
use qrcode::QrCode;
use qrcode::render::svg;
use rust_embed::Embed;
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;

#[derive(Embed)]
#[folder = "../../public"]
struct PublicAssets;

struct AuthFailure {
    count: u32,
    locked_until: Option<Instant>,
}

struct AppState {
    monitor_mgr: Mutex<MonitorManager>,
    app_detector: Mutex<AppDetector>,
    telemetry: Mutex<VecDeque<serde_json::Value>>,
    auth_failures: Mutex<HashMap<String, AuthFailure>>,
    clients_count: Mutex<usize>,
    broadcast_tx: broadcast::Sender<String>,
    local_ip: String,
    lan_ips: Vec<network::LanInterface>,
    http_port: u16,
    https_port: u16,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn is_loopback(addr: &SocketAddr) -> bool {
    addr.ip().is_loopback()
}

fn json_error(status: StatusCode, code: &str, msg: &str) -> Response {
    (
        status,
        Json(serde_json::json!({
            "success": false,
            "code": code,
            "error": msg,
        })),
    )
        .into_response()
}

async fn api_ping(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let ips: Vec<String> = state.lan_ips.iter().map(|i| i.address.clone()).collect();
    Json(serde_json::json!({
        "app": "RemotePC+",
        "version": "3.0.0",
        "name": network::get_hostname(),
        "ip": state.local_ip,
        "ips": ips,
        "httpPort": state.http_port,
        "httpsPort": state.https_port,
    }))
}

async fn api_info(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let mm = state.monitor_mgr.lock().expect("monitor_mgr lock");
    let ad = state.app_detector.lock().expect("app_detector lock");
    let clients = *state.clients_count.lock().expect("clients lock");
    let http_url = format!("http://{}:{}", state.local_ip, state.http_port);
    let https_url = format!("https://{}:{}", state.local_ip, state.https_port);

    Json(serde_json::json!({
        "appName": "RemotePC+",
        "hostname": network::get_hostname(),
        "localIp": state.local_ip,
        "allIps": state.lan_ips,
        "httpUrl": http_url,
        "httpsUrl": https_url,
        "clientsCount": clients,
        "monitors": mm.monitors,
        "context": ad.state,
        "settings": mm.settings,
    }))
}

async fn api_save_settings(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    body: Bytes,
) -> Response {
    if !is_loopback(&addr) {
        return json_error(
            StatusCode::FORBIDDEN,
            "LOCALHOST_ONLY",
            "Bu uca yalnizca yerel bilgisayardan (localhost) erisilebilir.",
        );
    }

    let Ok(patch_val) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return json_error(
            StatusCode::BAD_REQUEST,
            "INVALID_JSON",
            "Gecersiz JSON govdesi",
        );
    };

    let (monitors_val, settings_val, rules) = {
        let mut mm = state.monitor_mgr.lock().expect("monitor_mgr lock");
        let mut merged_val = serde_json::to_value(&mm.settings).unwrap_or_default();
        if let (Some(base), Some(patch)) = (merged_val.as_object_mut(), patch_val.as_object()) {
            for (k, v) in patch {
                base.insert(k.clone(), v.clone());
            }
        }
        let Ok(new_settings) = serde_json::from_value::<Settings>(merged_val) else {
            return json_error(
                StatusCode::BAD_REQUEST,
                "INVALID_SETTINGS",
                "Gecersiz ayar yapisi",
            );
        };
        let serialized = match serde_json::to_string_pretty(&new_settings) {
            Ok(s) => s,
            Err(e) => {
                return json_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SETTINGS_SAVE_FAILED",
                    &e.to_string(),
                );
            }
        };
        if let Err(e) = std::fs::write("./settings.json", serialized) {
            return json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SETTINGS_SAVE_FAILED",
                &e.to_string(),
            );
        }
        mm.settings = new_settings;
        mm.refresh_monitors();
        (
            serde_json::to_value(&mm.monitors).unwrap_or_default(),
            serde_json::to_value(&mm.settings).unwrap_or_default(),
            mm.settings.app_context_rules.clone(),
        )
    };

    {
        let mut ad = state.app_detector.lock().expect("app_detector lock");
        ad.set_rules(rules);
    }

    let msg = serde_json::json!({
        "type": "settings_updated",
        "settings": settings_val,
        "monitors": monitors_val,
    });
    let _ = state.broadcast_tx.send(msg.to_string());

    Json(serde_json::json!({
        "success": true,
        "settings": settings_val,
    }))
    .into_response()
}

async fn api_get_telemetry(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let buf = state.telemetry.lock().expect("telemetry lock");
    let data: Vec<_> = buf.iter().cloned().collect();
    Json(serde_json::json!({
        "count": data.len(),
        "data": data,
    }))
}

fn push_telemetry(buf: &mut VecDeque<serde_json::Value>, mut item: serde_json::Value) {
    if buf.len() > 200 {
        buf.pop_front();
    }
    if let Some(obj) = item.as_object_mut() {
        obj.insert("t".to_string(), serde_json::json!(now_ms() as u64));
    }
    buf.push_back(item);
}

async fn api_post_telemetry(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return json_error(
            StatusCode::BAD_REQUEST,
            "INVALID_JSON",
            "Gecersiz JSON govdesi",
        );
    };

    let count = {
        let mut buf = state.telemetry.lock().expect("telemetry lock");
        if let Some(arr) = val.as_array() {
            for item in arr {
                push_telemetry(&mut buf, item.clone());
            }
        } else {
            push_telemetry(&mut buf, val);
        }
        buf.len()
    };

    Json(serde_json::json!({
        "success": true,
        "count": count,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct QrQuery {
    https: Option<String>,
}

async fn api_qr(State(state): State<Arc<AppState>>, Query(q): Query<QrQuery>) -> Response {
    let is_https = q.https.as_deref() == Some("true");
    let target_url = if is_https {
        format!("https://{}:{}", state.local_ip, state.https_port)
    } else {
        format!("http://{}:{}", state.local_ip, state.http_port)
    };

    let Ok(code) = QrCode::new(target_url.as_bytes()) else {
        return json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "QR_GENERATION_FAILED",
            "QR olusturulamadi",
        );
    };

    let svg_str = code
        .render()
        .min_dimensions(200, 200)
        .dark_color(svg::Color("#f5f5f7"))
        .light_color(svg::Color("#1c1c1e"))
        .build();
    let encoded = base64::engine::general_purpose::STANDARD.encode(svg_str.as_bytes());
    let data_url = format!("data:image/svg+xml;base64,{encoded}");

    Json(serde_json::json!({
        "url": target_url,
        "qr": data_url,
    }))
    .into_response()
}

async fn serve_admin(ConnectInfo(addr): ConnectInfo<SocketAddr>) -> Response {
    if !is_loopback(&addr) {
        return json_error(
            StatusCode::FORBIDDEN,
            "LOCALHOST_ONLY",
            "Bu uca yalnizca yerel bilgisayardan (localhost) erisilebilir.",
        );
    }
    serve_embedded("admin.html")
}

async fn serve_index() -> Response {
    serve_embedded("index.html")
}

async fn serve_static(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.is_empty() {
        return serve_embedded("index.html");
    }
    serve_embedded(path)
}

fn serve_embedded(path: &str) -> Response {
    match PublicAssets::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            let mut resp = content.data.into_owned().into_response();
            if let Ok(hv) = HeaderValue::from_str(mime.as_ref()) {
                resp.headers_mut().insert(header::CONTENT_TYPE, hv);
            }
            resp
        }
        None => (StatusCode::NOT_FOUND, "Not Found").into_response(),
    }
}

async fn ws_or_index(
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Response {
    if let Ok(ws_upgrade) = ws {
        let client_ip = addr.ip().to_string();
        return ws_upgrade.on_upgrade(move |socket| handle_ws(socket, state, client_ip));
    }
    serve_index().await
}

async fn handle_ws(mut socket: WebSocket, state: Arc<AppState>, client_ip: String) {
    {
        let mut c = state.clients_count.lock().expect("clients lock");
        *c += 1;
    }

    let (mut is_authenticated, init_json) = {
        let mm = state.monitor_mgr.lock().expect("monitor_mgr lock");
        let ad = state.app_detector.lock().expect("app_detector lock");
        let pin_enabled = mm.settings.security.pin_auth_enabled;
        let authed = !pin_enabled;
        let init_msg = serde_json::json!({
            "type": "init",
            "monitors": mm.monitors,
            "context": ad.state.context,
            "processName": ad.state.process_name,
            "windowTitle": ad.state.window_title,
            "settings": mm.settings,
            "requiresAuth": !authed,
            "serverTime": now_ms() as u64,
        });
        (authed, init_msg.to_string())
    };

    if socket.send(Message::Text(init_json.into())).await.is_err() {
        let mut c = state.clients_count.lock().expect("clients lock");
        *c = c.saturating_sub(1);
        return;
    }

    let mut rx = state.broadcast_tx.subscribe();

    loop {
        tokio::select! {
            bcast = rx.recv() => {
                if let Ok(text) = bcast
                    && socket.send(Message::Text(text.into())).await.is_err()
                {
                    break;
                }
            }
            incoming = socket.recv() => {
                let Some(Ok(msg)) = incoming else { break };
                let Message::Text(raw_text) = msg else {
                    if matches!(msg, Message::Close(_)) { break; }
                    continue;
                };
                let Ok(data) = serde_json::from_str::<serde_json::Value>(&raw_text) else { continue };
                let msg_type = data.get("type").and_then(|v| v.as_str()).unwrap_or("");

                if msg_type == "auth" {
                    let reply = handle_auth(&state, &client_ip, data.get("pin").and_then(|v| v.as_str()).unwrap_or(""), &mut is_authenticated);
                    if socket.send(Message::Text(reply.into())).await.is_err() { break; }
                    continue;
                }

                if !is_authenticated {
                    let req_msg = serde_json::json!({ "type": "auth_required", "code": "AUTH_REQUIRED" }).to_string();
                    if socket.send(Message::Text(req_msg.into())).await.is_err() { break; }
                    continue;
                }

                if let Some(reply) = dispatch_ws_command(&state, msg_type, &data)
                    && socket.send(Message::Text(reply.into())).await.is_err()
                {
                    break;
                }
            }
        }
    }

    let mut c = state.clients_count.lock().expect("clients lock");
    *c = c.saturating_sub(1);
}

fn handle_auth(
    state: &Arc<AppState>,
    client_ip: &str,
    pin: &str,
    is_authenticated: &mut bool,
) -> String {
    let now = Instant::now();
    {
        let mut map = state.auth_failures.lock().expect("auth lock");
        if let Some(rec) = map.get(client_ip)
            && let Some(until) = rec.locked_until
            && until > now
        {
            let wait_sec = until.duration_since(now).as_secs().max(1);
            return serde_json::json!({
                "type": "auth_result",
                "success": false,
                "code": "RATE_LIMITED",
                "error": format!("Too many failed attempts. Wait {wait_sec}s."),
            })
            .to_string();
        }
        let target_pin = {
            let mm = state.monitor_mgr.lock().expect("monitor_mgr lock");
            if mm.settings.security.pin.is_empty() {
                "1234".to_string()
            } else {
                mm.settings.security.pin.clone()
            }
        };
        if pin == target_pin {
            map.remove(client_ip);
            *is_authenticated = true;
            return serde_json::json!({ "type": "auth_result", "success": true }).to_string();
        }
        let entry = map.entry(client_ip.to_string()).or_insert(AuthFailure {
            count: 0,
            locked_until: None,
        });
        entry.count += 1;
        if entry.count >= 5 {
            entry.locked_until = Some(now + Duration::from_secs(30));
            entry.count = 0;
        }
    }
    serde_json::json!({
        "type": "auth_result",
        "success": false,
        "code": "INVALID_PIN",
        "error": "Hatalı PIN kodu!",
    })
    .to_string()
}

fn dispatch_ws_command(
    state: &Arc<AppState>,
    msg_type: &str,
    data: &serde_json::Value,
) -> Option<String> {
    match msg_type {
        "move" => {
            let dx = data.get("dx").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let dy = data.get("dy").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let res = {
                let mut mm = state.monitor_mgr.lock().expect("monitor_mgr lock");
                mm.process_movement(dx, dy)
            };
            {
                let mut buf = state.telemetry.lock().expect("telemetry lock");
                push_telemetry(
                    &mut buf,
                    serde_json::json!({
                        "type": "move",
                        "dx": dx,
                        "dy": dy,
                        "monId": res.current_monitor_id,
                    }),
                );
            }
            data.get("t").map(|t| {
                serde_json::json!({
                    "type": "move_ack",
                    "t": t,
                    "boundaryHit": res.boundary_hit,
                    "monId": res.current_monitor_id,
                })
                .to_string()
            })
        }
        "move_abs" => {
            let x = data.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y = data.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
            win32::set_cursor_pos(x, y);
            None
        }
        "click" => {
            let btn = data
                .get("button")
                .and_then(|v| v.as_str())
                .unwrap_or("left");
            let st = data
                .get("state")
                .and_then(|v| v.as_str())
                .unwrap_or("click");
            win32::mouse_click(btn, st);
            None
        }
        "scroll" => {
            let dy = data.get("dy").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let dx = data.get("dx").and_then(|v| v.as_f64()).unwrap_or(0.0);
            win32::scroll_wheel(dy, dx);
            None
        }
        "zoom" => {
            let delta = data.get("delta").and_then(|v| v.as_f64()).unwrap_or(0.0);
            win32::zoom(delta);
            None
        }
        "key" => {
            if let Some(k) = data.get("key").and_then(|v| v.as_str()) {
                let st = data
                    .get("state")
                    .and_then(|v| v.as_str())
                    .unwrap_or("press");
                win32::key_press(k, st);
            }
            None
        }
        "type" => {
            if let Some(txt) = data.get("text").and_then(|v| v.as_str()) {
                win32::type_string(txt);
            }
            None
        }
        "macro" => {
            if let Some(arr) = data.get("keys").and_then(|v| v.as_array()) {
                let keys: Vec<String> = arr
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect();
                win32::run_combo(&keys);
            }
            None
        }
        "media" => {
            if let Some(act) = data.get("action").and_then(|v| v.as_str()) {
                win32::media_control(act);
            }
            None
        }
        "presentation" => {
            if let Some(act) = data.get("action").and_then(|v| v.as_str()) {
                win32::presentation_control(act);
            }
            None
        }
        "monitor_jump" => {
            let mon_id = data.get("monitorId").and_then(|v| v.as_i64()).unwrap_or(1) as i32;
            let mm = state.monitor_mgr.lock().expect("monitor_mgr lock");
            mm.jump_to_monitor(mon_id).map(|j| {
                serde_json::json!({
                    "type": "monitor_jumped",
                    "monitorId": j.monitor_id,
                    "x": j.x,
                    "y": j.y,
                })
                .to_string()
            })
        }
        "loupe_req" => {
            let w = data.get("width").and_then(|v| v.as_i64()).unwrap_or(120) as i32;
            let h = data.get("height").and_then(|v| v.as_i64()).unwrap_or(120) as i32;
            win32::capture_loupe_around_cursor(w, h).map(|f| {
                serde_json::json!({
                    "type": "loupe_frame",
                    "data": f.data,
                    "x": f.x,
                    "y": f.y,
                    "width": f.width,
                    "height": f.height,
                })
                .to_string()
            })
        }
        "ping" => Some(
            serde_json::json!({
                "type": "pong",
                "t": data.get("t"),
                "serverTime": now_ms() as u64,
            })
            .to_string(),
        ),
        "clipboard_set" => {
            if let Some(text) = data.get("text").and_then(|v| v.as_str())
                && text.len() <= 20000
            {
                let utf16: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
                let b64 = base64::engine::general_purpose::STANDARD.encode(&utf16);
                let ps = format!(
                    "$t=[System.Text.Encoding]::Unicode.GetString([System.Convert]::FromBase64String('{b64}')); Set-Clipboard -Value $t"
                );
                let ok = Command::new("powershell")
                    .args(["-NoProfile", "-Command", &ps])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                let paste = data.get("paste").and_then(|v| v.as_bool()).unwrap_or(false);
                if ok && paste {
                    win32::run_combo(&["ctrl".to_string(), "v".to_string()]);
                }
                return Some(
                    serde_json::json!({
                        "type": "clipboard_ack",
                        "success": ok,
                        "pasted": paste,
                    })
                    .to_string(),
                );
            }
            None
        }
        "clipboard_get" => {
            let out = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Get-Clipboard -Raw",
                ])
                .output();
            let text = out
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default();
            Some(
                serde_json::json!({
                    "type": "clipboard_data",
                    "text": text,
                })
                .to_string(),
            )
        }
        "open_url" => {
            if let Some(url) = data.get("url").and_then(|v| v.as_str()) {
                let trimmed = url.trim();
                if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
                    let safe = trimmed.replace('"', "");
                    let _ = Command::new("cmd").args(["/C", "start", "", &safe]).spawn();
                }
            }
            None
        }
        "launch_app" => {
            if let Some(app) = data.get("app").and_then(|v| v.as_str()) {
                let target = match app {
                    "browser" => Some("https://www.google.com"),
                    "youtube" => Some("https://www.youtube.com"),
                    "spotify" => Some("spotify:"),
                    "explorer" => Some("explorer.exe"),
                    "notepad" => Some("notepad.exe"),
                    "calc" => Some("calc.exe"),
                    "settings" => Some("ms-settings:"),
                    "taskmgr" => Some("taskmgr.exe"),
                    _ => None,
                };
                if let Some(t) = target {
                    let _ = Command::new("cmd").args(["/C", "start", "", t]).spawn();
                }
            }
            None
        }
        "system_power" => {
            if let Some(act) = data.get("action").and_then(|v| v.as_str()) {
                match act {
                    "lock" => {
                        let _ = Command::new("rundll32.exe")
                            .arg("user32.dll,LockWorkStation")
                            .spawn();
                    }
                    "sleep" => {
                        let _ = Command::new("powershell")
                            .args([
                                "-NoProfile",
                                "-Command",
                                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState([System.Windows.Forms.PowerState]::Suspend, $false, $false)",
                            ])
                            .spawn();
                    }
                    "display_off" => {
                        let _ = Command::new("powershell")
                            .args([
                                "-NoProfile",
                                "-Command",
                                "(Add-Type '[DllImport(\"user32.dll\")]public static extern int SendMessage(int h,int m,int w,int l);' -Name a -Pas)::SendMessage(-1,0x0112,0xF170,2)",
                            ])
                            .spawn();
                    }
                    _ => {}
                }
            }
            None
        }
        _ => None,
    }
}

#[tokio::main]
async fn main() {
    let mm = MonitorManager::new();
    let port_from_env = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok());
    let http_port = port_from_env.unwrap_or(mm.settings.http_port);
    let https_port = std::env::var("HTTPS_PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(mm.settings.https_port);

    let rules = mm.settings.app_context_rules.clone();
    let lan_ips = network::get_local_lan_ips();
    let local_ip = lan_ips
        .first()
        .map(|i| i.address.clone())
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let all_ips: Vec<String> = lan_ips.iter().map(|i| i.address.clone()).collect();

    let (broadcast_tx, _) = broadcast::channel::<String>(64);
    let state = Arc::new(AppState {
        monitor_mgr: Mutex::new(mm),
        app_detector: Mutex::new(AppDetector::new(rules)),
        telemetry: Mutex::new(VecDeque::with_capacity(205)),
        auth_failures: Mutex::new(HashMap::new()),
        clients_count: Mutex::new(0),
        broadcast_tx,
        local_ip: local_ip.clone(),
        lan_ips,
        http_port,
        https_port,
    });

    // Background app detector (800ms)
    {
        let st = Arc::clone(&state);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(800));
            loop {
                interval.tick().await;
                let changed = {
                    let mut ad = st.app_detector.lock().expect("app_detector lock");
                    ad.check_active_app()
                };
                if let Some(info) = changed {
                    let payload = serde_json::json!({
                        "type": "context_update",
                        "context": info.context,
                        "processName": info.process_name,
                        "windowTitle": info.window_title,
                    });
                    let _ = st.broadcast_tx.send(payload.to_string());
                }
            }
        });
    }

    // Background system telemetry (CPU, RAM, Battery every 4s)
    {
        let st = Arc::clone(&state);
        tokio::spawn(async move {
            let (mut prev_idle, mut prev_total) = win32::sample_cpu_times();
            let mut interval = tokio::time::interval(Duration::from_secs(4));
            loop {
                interval.tick().await;
                let has_clients = *st.clients_count.lock().expect("clients lock") > 0;
                if !has_clients {
                    continue;
                }
                let (cur_idle, cur_total) = win32::sample_cpu_times();
                let idle_diff = cur_idle.saturating_sub(prev_idle);
                let total_diff = cur_total.saturating_sub(prev_total);
                prev_idle = cur_idle;
                prev_total = cur_total;
                let cpu = if total_diff == 0 {
                    0
                } else {
                    (((total_diff - idle_diff) as f64 / total_diff as f64) * 100.0)
                        .round()
                        .clamp(0.0, 100.0) as u8
                };
                let ram = win32::get_ram_percent();
                let bat = win32::get_battery_status();
                let payload = serde_json::json!({
                    "type": "system_stats",
                    "cpu": cpu,
                    "ram": ram,
                    "battery": bat.percent,
                    "charging": bat.charging,
                });
                let _ = st.broadcast_tx.send(payload.to_string());
            }
        });
    }

    // UDP discovery only when not running under isolated replay PORT override
    if port_from_env.is_none() {
        tokio::spawn(network::run_udp_discovery(
            http_port,
            https_port,
            local_ip.clone(),
            all_ips,
        ));
    }

    let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);
    // Start native Windows tray unless running headless under test/CI PORT env
    if port_from_env.is_none() && std::env::var("REMOTEPC_NO_TRAY").is_err() {
        tray::spawn_tray_thread(http_port, local_ip.clone(), shutdown_tx);
    }

    let app = Router::new()
        .route("/", get(ws_or_index))
        .route("/admin", get(serve_admin))
        .route("/api/ping", get(api_ping))
        .route("/api/info", get(api_info))
        .route("/api/settings", post(api_save_settings))
        .route(
            "/api/telemetry",
            get(api_get_telemetry).post(api_post_telemetry),
        )
        .route("/api/qr", get(api_qr))
        .fallback(any(serve_static))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], http_port)))
        .await
        .expect("binding HTTP port");
    let listener = listener.tap_io(|tcp| {
        let _ = tcp.set_nodelay(true);
    });

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = shutdown_rx.changed() => {}
        }
    })
    .await
    .expect("serving axum");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_win32_cursor_and_monitors() {
        let _pos = win32::get_cursor_pos();
        let mons = win32::enumerate_monitors();
        assert!(!mons.is_empty());
    }

    #[test]
    fn test_win32_battery_and_ram() {
        let ram = win32::get_ram_percent();
        assert!(ram <= 100);
        let bat = win32::get_battery_status();
        if let Some(pct) = bat.percent {
            assert!(pct <= 100);
        }
    }

    #[test]
    fn test_monitor_manager_subpixel_and_movement() {
        let mut mm = MonitorManager::new();
        let res = mm.process_movement(0.1, 0.1);
        assert!(res.current_monitor_id >= 1);
    }

    #[test]
    fn test_loupe_capture() {
        let frame = win32::capture_loupe_around_cursor(64, 64);
        assert!(frame.is_some());
        let f = frame.unwrap();
        assert_eq!(f.width, 64);
        assert!(!f.data.is_empty());
    }
}
