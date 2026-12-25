# Migration Map — RemotePC+ v3.0 (Pure Rust PC Server + Tray)

**Goal:** Standalone native Windows executable (`RemotePCPlus.exe`) replacing Node.js backend + C# tray, while keeping `public/` and `android/` intact.
**Decisions:** [DECISIONS.md](DECISIONS.md) | **Glossary:** [GLOSSARY.md](GLOSSARY.md)

## Units & Status

| Wave | Unit | Original File(s) | Rust Target | Status |
| :--- | :--- | :--- | :--- | :--- |
| Keep | Web/PWA Frontend | `public/**` | Embedded via `rust-embed` | `keep` |
| Keep | Android Native App | `android/**` | Unchanged (Kotlin) | `keep` |
| 0 | Win32 FFI Layer | `win32_api.js` | `rust/win32_api/` + `rust/app` | `open` |
| 1 | App Context Detector | `app_detector.js` | `rust/app_detector/` + `rust/app` | `open` |
| 1 | Multi-Monitor Engine | `monitor_manager.js` | `rust/monitor_manager/` + `rust/app` | `open` |
| 2 | HTTP/WS/UDP Server & Tray | `server.js`, `tray/RemotePCPlusTray.cs` | `rust/app` | `open` |
| 2 | Integration Tests | `test_integration.js` | `cargo test` + `app replay` | `open` |

## Checkpoints
- **Checkpoint 1:** Rust toolchain ready + research complete + `app record` baseline captured.
- **Checkpoint 2:** `rust/app` front-door running and replaying 100% against Node.js.
- **Checkpoint 3:** Wave 0 & Wave 1 units ported and passing `gate`.
- **Checkpoint 4:** Wave 2 (`server.js` + native tray) lifted to pure Rust binary, `obligations --check` clean, `app replay` 100%.
