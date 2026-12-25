# Research: Win32 FFI (`koffi` -> `windows` crate)

- **Target Crate:** `windows = { version = "0.58", features = ["Win32_Foundation", "Win32_Graphics_Gdi", "Win32_System_Power", "Win32_System_Threading", "Win32_UI_Input_KeyboardAndMouse", "Win32_UI_WindowsAndMessaging"] }`
- **API Mapping:**
  - `GetCursorPos` / `SetCursorPos` -> `windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos}`
  - `mouse_event` / `keybd_event` / `SendInput` -> `windows::Win32::UI::Input::KeyboardAndMouse::{mouse_event, keybd_event, SendInput, INPUT, KEYBDINPUT, INPUT_KEYBOARD, KEYEVENTF_UNICODE, KEYEVENTF_KEYUP}`
  - `EnumDisplayMonitors` / `GetMonitorInfoW` -> `windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, MONITORINFOEXW}`
  - `GetDC` / `CreateCompatibleDC` / `BitBlt` / `GetDIBits` -> `windows::Win32::Graphics::Gdi::*` (RAII Drop guard for `DeleteObject` / `DeleteDC` / `ReleaseDC` prevents GDI leaks)
  - `GetSystemPowerStatus` -> `windows::Win32::System::Power::GetSystemPowerStatus`
  - `GetForegroundWindow` / `GetWindowTextW` / `GetWindowThreadProcessId` / `OpenProcess` / `QueryFullProcessImageNameW` -> `Win32_UI_WindowsAndMessaging` + `Win32_System_Threading`
- **Semantic Traps:**
  - `MONITORINFOEXW.cbSize` must be `std::mem::size_of::<MONITORINFOEXW>() as u32`.
  - `GetDIBits` with negative `biHeight` gives top-down BGRA; swap B and R channels to produce identical RGBA output as `win32_api.js`.
  - `SendInput` `INPUT` struct size is `std::mem::size_of::<INPUT>() as i32`.
