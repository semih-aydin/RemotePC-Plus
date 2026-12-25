# Glossary — RemotePC+ v3.0

| Original (JS/C#) | Meaning | Rust Name |
| :--- | :--- | :--- |
| `MonitorInfo` | Display geometry, DPI multiplier & acceleration profile | `monitor::MonitorInfo` |
| `boundaryMagnetism` | Soft edge resistance between adjacent displays | `monitor::BoundaryMagnetism` |
| `fracX`, `fracY` | Sub-pixel residual movement accumulator | `MonitorManager::frac_x`, `frac_y` |
| `AppDetector` | Foreground window title & process context poller | `app_detector::AppDetector` |
| `captureLoupeAroundCursor` | GDI BitBlt RGBA capture around cursor | `win32::capture_loupe_around_cursor` |
| `getBatteryStatus` | `GetSystemPowerStatus` battery & AC readout | `win32::BatteryStatus` |
| `telemetryBuffer` | Ring buffer of last 200 input telemetry samples | `state::TelemetryBuffer` |
| `authFailures` | Per-IP PIN brute-force rate-limit tracker | `state::AuthRateLimiter` |
| `DISCOVER_REMOTEPC` | UDP port 5055 LAN discovery probe | `discovery::run_udp_discovery` |
| `TrayApplicationContext` | Native Windows notification area icon & menu | `tray::run_tray` |
