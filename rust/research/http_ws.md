# Research: HTTP/WS (`express` + `ws` + `qrcode` + `selfsigned` -> Rust)

- **HTTP & WebSocket:** `axum = { version = "0.7", features = ["ws"] }` on `tokio = { version = "1", features = ["full"] }`.
  - `TCP_NODELAY` enabled on accepted TCP streams (`stream.set_nodelay(true)`).
  - `axum::extract::ws` disables permessage-deflate by default (matches `perMessageDeflate: false`).
  - Static assets (`public/`) embedded via `rust-embed = "8"` so zero external `public/` folder is needed at runtime.
- **QR Code:** `qrcode = "0.14"` + `image` (or SVG data URL `data:image/svg+xml;base64,...` / PNG base64) matching `/api/qr?https=true|false` returning `{"url", "qr"}`.
- **Self-Signed TLS:** `rcgen = "0.13"` + `tokio-rustls` generates an in-memory/on-disk cert for `localIp`, `localhost`, `127.0.0.1` without invoking PowerShell.
- **Distinct Error Codes:**
  - `400 INVALID_JSON` — malformed JSON body
  - `403 LOCALHOST_ONLY` — non-loopback access to `/admin` or `POST /api/settings`
  - `500 SETTINGS_SAVE_FAILED` — failure writing `settings.json`
  - `500 QR_GENERATION_FAILED` — QR encoding error
