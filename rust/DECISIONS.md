# Architecture Decision Records — RemotePC+ v3.0 (Rust)

## ADR-001: Target Shape & Keep Units
Status: accepted (2026-12-25)
Context: RemotePC+ consists of a Node.js backend (`server.js`, `win32_api.js`, `monitor_manager.js`, `app_detector.js`), a C# WinForms System Tray launcher (`tray/RemotePCPlusTray.cs`), a browser/PWA frontend (`public/`), and a native Kotlin Android app (`android/`).
Decision: Port the entire PC server and Windows System Tray into a single standalone Rust executable (`rust/app`). Keep `public/` (HTML/CSS/JS) and `android/` (Kotlin) unchanged, embedding `public/` inside the Rust binary via `rust-embed` and preserving the exact WebSocket, HTTP `/api/*`, and UDP 5055 discovery wire protocol.
Consequences: Zero Node.js runtime or `node_modules` needed at runtime; Android APK and Web UI continue to work seamlessly without protocol changes.

## ADR-002: Rust Crate Stack
Status: accepted (2026-12-25)
Context: `analyze --whole-app` flagged `koffi`, `qrcode`, `selfsigned`, `express`, and `ws` for replacement.
Decision:
- `express` -> `axum` (HTTP routes, static fallback, WebSocket upgrade)
- `ws` -> `axum::extract::ws` / `tokio-tungstenite` on `tokio`
- `koffi` -> `windows` crate (official Win32 bindings: `Win32_UI_Input_KeyboardAndMouse`, `Win32_Graphics_Gdi`, `Win32_UI_WindowsAndMessaging`, `Win32_System_Power`, `Win32_System_Threading`)
- `qrcode` -> `qrcode` crate (SVG/PNG data URL generation)
- `selfsigned` -> `rcgen` + `tokio-rustls` (optional HTTPS server on port 5443)
- `RemotePCPlusTray.cs` -> `tray-icon` + `muda` (native Windows tray without .NET subprocess)
- Static assets -> `rust-embed`
Consequences: Single ~4-6 MB native Windows executable with minimal memory footprint.

## ADR-003: Distinct Error Codes & Equivalence Bar
Status: accepted (2026-12-25)
Context: The user requested distinct error codes/modes for every error path rather than generic status-only checks.
Decision: Every HTTP and WebSocket error response includes a deterministic HTTP status code and a structured JSON payload `{"success": false, "code": "<ERROR_CODE>", "error": "<message>"}`. `app replay` validates both HTTP status and structured error codes/fields.
Consequences: Client apps and tests can distinguish `LOCALHOST_ONLY`, `SETTINGS_SAVE_FAILED`, `QR_GENERATION_FAILED`, `INVALID_PIN`, `RATE_LIMITED`, `AUTH_REQUIRED`, and `MONITOR_NOT_FOUND` cleanly.

## ADR-004: Compatibility & Config
Status: accepted (2026-12-25)
Context: Existing users have `settings.json` and expect ports 5000 (HTTP), 5443 (HTTPS), and 5055 (UDP discovery).
Decision: Preserve `settings.json` schema, default ports (`5000`, `5443`, `5055`), and all WebSocket message `type` names (`init`, `auth`, `move`, `click`, `scroll`, `zoom`, `key`, `type`, `macro`, `media`, `presentation`, `monitor_jump`, `loupe_req`, `ping`, `clipboard_set`, `clipboard_get`, `open_url`, `launch_app`, `system_power`).
Consequences: Drop-in compatibility with RemotePC+ Android v2.3.0 and Web/PWA clients.

## ADR-005: Toolchain & Target Platform
Status: accepted (2026-12-25)
Context: Windows 10/11 x64 target; MinGW `cc` (16.1.0) is present while MSVC Build Tools are not installed.
Decision: Use `rustup` with the lightest working Windows x64 toolchain (`x86_64-pc-windows-gnu` if MSVC linker is absent, or `x86_64-pc-windows-msvc` if available). Target Windows 10/11 x64 (`remote-pc-plus.exe`).
Consequences: Fast local builds and CI builds via GitHub Actions.
