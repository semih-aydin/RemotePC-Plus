<div align="center">

<img src="public/assets/logo.svg" alt="RemotePC+" width="84" height="84" />

# RemotePC+

**Wireless trackpad, multi-monitor controller, and media remote for Windows.**

[![Download Latest](https://img.shields.io/github/v/release/semih-aydin/RemotePC-Plus?label=Download&color=0A84FF&style=flat-square)](https://github.com/semih-aydin/RemotePC-Plus/releases/latest)
[![Build](https://github.com/semih-aydin/RemotePC-Plus/actions/workflows/build-apk.yml/badge.svg)](https://github.com/semih-aydin/RemotePC-Plus/actions/workflows/build-apk.yml)
[![License](https://img.shields.io/badge/License-MIT-1C1C1E?style=flat-square)](LICENSE)

<br />

<img src='docs/hero.png' alt='RemotePC+ Hero' width='100%' />

</div>

---

## Download

| Platform | Package | Requirements |
| :--- | :--- | :--- |
| **Windows Installer** | [`RemotePCPlus-Setup.exe`](https://github.com/semih-aydin/RemotePC-Plus/releases/latest) | Windows 10 / 11 (x64) |
| **Windows Portable** | [`RemotePCPlus-Portable.exe`](https://github.com/semih-aydin/RemotePC-Plus/releases/latest) | Windows 10 / 11 (x64, 1.5 MB) |
| **Android** | [`RemotePC-Plus-Android.apk`](https://github.com/semih-aydin/RemotePC-Plus/releases/latest) | Android 7.0+ |

### Setup

1. **Windows:** Run `RemotePCPlus-Setup.exe` (includes auto-start on boot, firewall rules, and shortcuts) — or launch `RemotePCPlus-Portable.exe` directly in the system tray. Double-click the tray icon to open the Control Center.
2. **Android:** Install `RemotePC-Plus-Android.apk` and open it on the same Wi-Fi network. Your PC is discovered automatically via LAN broadcast.

---

## Capabilities

<p align='center'>
  <img src='docs/capabilities.png' alt='RemotePC+ Capabilities' width='100%' />
</p>

- **Precision Trackpad** — 120Hz native touch input, velocity-based acceleration, tap-to-click, double-tap drag, two-finger scroll/zoom/right-click, and three-finger middle-click & display switching.
- **Multi-Monitor Engine** — Automatic Win32 display layout detection, per-display DPI profiles, instant display jump, and boundary magnetism.
- **Media & Presentation Remote** — Playback, volume, slide navigation, hardware volume key mapping, and quick desktop shortcuts.
- **Native Windows Integration** — Direct Win32 FFI (`user32`, `gdi32`, `kernel32`) with full Unicode/Turkish keyboard support (`SendInput`), real-time cursor magnifier, and a lightweight 26 KB system tray app.
- **Local-First Security** — Admin panel restricted to `localhost`, optional PIN authentication with rate limiting, and zero cloud dependency.

---

## Architecture

<p align='center'>
  <img src='docs/architecture.png' alt='RemotePC+ Architecture' width='100%' />
</p>

```text
RemotePC-Plus/
├── android/                  # Native Kotlin Android client
├── tray/                     # Windows System Tray app (C# / WinForms) & app.ico
├── public/                   # Web/PWA client & Desktop Control Center
├── scripts/                  # Firewall & tray build utilities
├── server.js                 # HTTP/HTTPS, WebSocket & UDP discovery server
├── win32_api.js              # Win32 FFI input & screen capture layer
├── monitor_manager.js        # Multi-monitor layout, DPI & boundary engine
├── app_detector.js           # Active window context detector
└── test_integration.js       # Integration test suite
```

---

## Building from Source

Requires **Windows 10/11** and **Node.js 18+**.

```bash
git clone https://github.com/semih-aydin/RemotePC-Plus.git
cd RemotePC-Plus
npm install
npm start
```

```bash
npm test            # Run Win32 & multi-monitor integration tests
npm run build:tray  # Rebuild RemotePCPlus.exe
```

---

## License

MIT — Semih Aydın
