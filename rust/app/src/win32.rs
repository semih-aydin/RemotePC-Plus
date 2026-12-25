use base64::Engine;
use serde::Serialize;
use std::collections::HashMap;
use std::mem::size_of;
use std::sync::OnceLock;
use windows::Win32::Foundation::{BOOL, CloseHandle, FILETIME, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, EnumDisplayMonitors, GetDC, GetDIBits, GetMonitorInfoW,
    HDC, HMONITOR, MONITORINFOEXW, ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    GetSystemTimes, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, SendInput,
    VIRTUAL_KEY, keybd_event, mouse_event,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, SetCursorPos,
};
use windows::core::PWSTR;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawMonitor {
    pub handle: isize,
    pub device_name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveWindowInfo {
    pub title: String,
    pub process_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryStatus {
    pub has_battery: bool,
    pub percent: Option<u8>,
    pub charging: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoupeFrame {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub data: String,
}

fn vk_map() -> &'static HashMap<&'static str, u16> {
    static MAP: OnceLock<HashMap<&'static str, u16>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert("backspace", 0x08);
        m.insert("tab", 0x09);
        m.insert("enter", 0x0D);
        m.insert("return", 0x0D);
        m.insert("shift", 0x10);
        m.insert("ctrl", 0x11);
        m.insert("alt", 0x12);
        m.insert("pause", 0x13);
        m.insert("capslock", 0x14);
        m.insert("esc", 0x1B);
        m.insert("space", 0x20);
        m.insert("pageup", 0x21);
        m.insert("pagedown", 0x22);
        m.insert("end", 0x23);
        m.insert("home", 0x24);
        m.insert("left", 0x25);
        m.insert("up", 0x26);
        m.insert("right", 0x27);
        m.insert("down", 0x28);
        m.insert("insert", 0x2D);
        m.insert("delete", 0x2E);
        m.insert("win", 0x5B);
        m.insert("win_r", 0x5C);
        m.insert("f1", 0x70);
        m.insert("f2", 0x71);
        m.insert("f3", 0x72);
        m.insert("f4", 0x73);
        m.insert("f5", 0x74);
        m.insert("f6", 0x75);
        m.insert("f7", 0x76);
        m.insert("f8", 0x77);
        m.insert("f9", 0x78);
        m.insert("f10", 0x79);
        m.insert("f11", 0x7A);
        m.insert("f12", 0x7B);
        m.insert("vol_mute", 0xAD);
        m.insert("vol_down", 0xAE);
        m.insert("vol_up", 0xAF);
        m.insert("media_next", 0xB0);
        m.insert("media_prev", 0xB1);
        m.insert("media_stop", 0xB2);
        m.insert("media_play_pause", 0xB3);
        m.insert("0", 0x30);
        m.insert("1", 0x31);
        m.insert("2", 0x32);
        m.insert("3", 0x33);
        m.insert("4", 0x34);
        m.insert("5", 0x35);
        m.insert("6", 0x36);
        m.insert("7", 0x37);
        m.insert("8", 0x38);
        m.insert("9", 0x39);
        m.insert("a", 0x41);
        m.insert("b", 0x42);
        m.insert("c", 0x43);
        m.insert("d", 0x44);
        m.insert("e", 0x45);
        m.insert("f", 0x46);
        m.insert("g", 0x47);
        m.insert("h", 0x48);
        m.insert("i", 0x49);
        m.insert("j", 0x4A);
        m.insert("k", 0x4B);
        m.insert("l", 0x4C);
        m.insert("m", 0x4D);
        m.insert("n", 0x4E);
        m.insert("o", 0x4F);
        m.insert("p", 0x50);
        m.insert("q", 0x51);
        m.insert("r", 0x52);
        m.insert("s", 0x53);
        m.insert("t", 0x54);
        m.insert("u", 0x55);
        m.insert("v", 0x56);
        m.insert("w", 0x57);
        m.insert("x", 0x58);
        m.insert("y", 0x59);
        m.insert("z", 0x5A);
        m.insert("plus", 0xBB);
        m.insert("comma", 0xBC);
        m.insert("minus", 0xBD);
        m.insert("dot", 0xBE);
        m.insert("/", 0xBF);
        m.insert("slash", 0xBF);
        m.insert("`", 0xC0);
        m.insert("backtick", 0xC0);
        m
    })
}

pub fn get_cursor_pos() -> (i32, i32) {
    let mut pt = POINT::default();
    // SAFETY: `pt` is a valid stack-allocated POINT passed to Win32 GetCursorPos.
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    (pt.x, pt.y)
}

pub fn set_cursor_pos(x: f64, y: f64) {
    // SAFETY: Win32 SetCursorPos takes screen coordinates directly.
    unsafe {
        let _ = SetCursorPos(x.round() as i32, y.round() as i32);
    }
}

pub fn move_mouse_relative(dx: i32, dy: i32) {
    let (cx, cy) = get_cursor_pos();
    // SAFETY: Valid integer screen coordinates passed to SetCursorPos.
    unsafe {
        let _ = SetCursorPos(cx + dx, cy + dy);
    }
}

pub fn mouse_click(button: &str, state: &str) {
    let (down, up) = match button {
        "right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        "middle" => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
    };

    // SAFETY: Win32 mouse_event with valid button flags.
    unsafe {
        match state {
            "down" => mouse_event(down, 0, 0, 0, 0),
            "up" => mouse_event(up, 0, 0, 0, 0),
            "double" => {
                mouse_event(down, 0, 0, 0, 0);
                mouse_event(up, 0, 0, 0, 0);
                mouse_event(down, 0, 0, 0, 0);
                mouse_event(up, 0, 0, 0, 0);
            }
            _ => {
                mouse_event(down, 0, 0, 0, 0);
                mouse_event(up, 0, 0, 0, 0);
            }
        }
    }
}

pub fn scroll_wheel(delta_y: f64, delta_x: f64) {
    // SAFETY: Win32 mouse_event wheel scroll.
    unsafe {
        if delta_y != 0.0 {
            let amt = (delta_y * 120.0).round() as i32;
            mouse_event(MOUSEEVENTF_WHEEL, 0, 0, amt, 0);
        }
        if delta_x != 0.0 {
            let amt = (delta_x * 120.0).round() as i32;
            mouse_event(MOUSEEVENTF_HWHEEL, 0, 0, amt, 0);
        }
    }
}

pub fn zoom(delta: f64) {
    let ctrl = 0x11u8;
    let scroll_amt = if delta > 0.0 { 120i32 } else { -120i32 };
    // SAFETY: Pressing Ctrl, sending wheel, releasing Ctrl.
    unsafe {
        keybd_event(ctrl, 0, Default::default(), 0);
        mouse_event(MOUSEEVENTF_WHEEL, 0, 0, scroll_amt, 0);
        keybd_event(ctrl, 0, KEYEVENTF_KEYUP, 0);
    }
}

pub fn key_press(key_name: &str, state: &str) {
    let lower = key_name.to_lowercase();
    let Some(&vk) = vk_map().get(lower.as_str()) else {
        if key_name.chars().count() == 1 {
            type_string(key_name);
        }
        return;
    };
    let vk_u8 = vk as u8;
    // SAFETY: Win32 keybd_event with valid virtual key code.
    unsafe {
        match state {
            "down" => keybd_event(vk_u8, 0, Default::default(), 0),
            "up" => keybd_event(vk_u8, 0, KEYEVENTF_KEYUP, 0),
            _ => {
                keybd_event(vk_u8, 0, Default::default(), 0);
                keybd_event(vk_u8, 0, KEYEVENTF_KEYUP, 0);
            }
        }
    }
}

pub fn run_combo(keys: &[String]) {
    let mut vks = Vec::with_capacity(keys.len());
    for k in keys {
        let lower = k.to_lowercase();
        if let Some(&vk) = vk_map().get(lower.as_str()) {
            vks.push(vk as u8);
            // SAFETY: Valid virtual key press.
            unsafe { keybd_event(vk as u8, 0, Default::default(), 0) };
        }
    }
    for &vk in vks.iter().rev() {
        // SAFETY: Releasing pressed keys in reverse order.
        unsafe { keybd_event(vk, 0, KEYEVENTF_KEYUP, 0) };
    }
}

pub fn type_string(text: &str) {
    for ch in text.chars() {
        if ch == '\n' {
            key_press("enter", "press");
            continue;
        }
        if ch == '\t' {
            key_press("tab", "press");
            continue;
        }
        let mut buf = [0u16; 2];
        let units = ch.encode_utf16(&mut buf);
        for &code in units.iter() {
            let inputs = [
                INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VIRTUAL_KEY(0),
                            wScan: code,
                            dwFlags: KEYEVENTF_UNICODE,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
                INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VIRTUAL_KEY(0),
                            wScan: code,
                            dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
            ];
            // SAFETY: Stack-allocated INPUT array of 2 valid keyboard events.
            unsafe {
                SendInput(&inputs, size_of::<INPUT>() as i32);
            }
        }
    }
}

pub fn media_control(action: &str) {
    match action {
        "play_pause" | "play" | "pause" => key_press("media_play_pause", "press"),
        "next" => key_press("media_next", "press"),
        "prev" => key_press("media_prev", "press"),
        "vol_up" => key_press("vol_up", "press"),
        "vol_down" => key_press("vol_down", "press"),
        "mute" => key_press("vol_mute", "press"),
        _ => {}
    }
}

pub fn presentation_control(action: &str) {
    match action {
        "next" => key_press("pagedown", "press"),
        "prev" => key_press("pageup", "press"),
        "start" => key_press("f5", "press"),
        "stop" | "exit" => key_press("esc", "press"),
        "black" | "blank_black" => key_press("b", "press"),
        "white" | "blank_white" => key_press("w", "press"),
        _ => {}
    }
}

pub fn get_active_window_info() -> ActiveWindowInfo {
    // SAFETY: Win32 window & process query APIs with bounds-checked stack buffers.
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            return ActiveWindowInfo {
                title: String::new(),
                process_name: "unknown".to_string(),
            };
        }

        let mut title_buf = [0u16; 256];
        let title_len = GetWindowTextW(hwnd, &mut title_buf);
        let title = String::from_utf16_lossy(&title_buf[..title_len.max(0) as usize]);

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut process_name = "unknown".to_string();

        if pid != 0
            && let Ok(h_proc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
        {
            let mut exe_buf = [0u16; 512];
            let mut size = exe_buf.len() as u32;
            if QueryFullProcessImageNameW(
                h_proc,
                PROCESS_NAME_WIN32,
                PWSTR(exe_buf.as_mut_ptr()),
                &mut size,
            )
            .is_ok()
            {
                let full_path = String::from_utf16_lossy(&exe_buf[..size as usize]);
                if let Some(name) = full_path.rsplit('\\').next() {
                    process_name = name.to_lowercase().trim_end_matches(".exe").to_string();
                }
            }
            let _ = CloseHandle(h_proc);
        }

        ActiveWindowInfo {
            title,
            process_name,
        }
    }
}

unsafe extern "system" fn monitor_enum_proc(
    h_monitor: HMONITOR,
    _hdc: HDC,
    _lprc: *mut RECT,
    dw_data: LPARAM,
) -> BOOL {
    // SAFETY: `dw_data` is a valid `&mut Vec<RawMonitor>` pointer passed to EnumDisplayMonitors.
    unsafe {
        let list = &mut *(dw_data.0 as *mut Vec<RawMonitor>);
        let mut mi = MONITORINFOEXW::default();
        mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;

        if GetMonitorInfoW(h_monitor, &mut mi as *mut MONITORINFOEXW as *mut _).as_bool() {
            let end = mi
                .szDevice
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(mi.szDevice.len());
            let device_name = String::from_utf16_lossy(&mi.szDevice[..end]);
            let rc = mi.monitorInfo.rcMonitor;
            list.push(RawMonitor {
                handle: h_monitor.0 as isize,
                device_name,
                x: rc.left,
                y: rc.top,
                width: rc.right - rc.left,
                height: rc.bottom - rc.top,
                is_primary: (mi.monitorInfo.dwFlags & 1) != 0,
            });
        }
        BOOL(1)
    }
}

pub fn enumerate_monitors() -> Vec<RawMonitor> {
    let mut found = Vec::new();
    // SAFETY: EnumDisplayMonitors synchronously invokes `monitor_enum_proc` with `found` pointer.
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(monitor_enum_proc),
            LPARAM(&mut found as *mut Vec<RawMonitor> as isize),
        );
    }
    found
}

pub fn capture_loupe_around_cursor(width: i32, height: i32) -> Option<LoupeFrame> {
    if width <= 0 || height <= 0 || width > 512 || height > 512 {
        return None;
    }
    let (cx, cy) = get_cursor_pos();
    let src_x = cx - width / 2;
    let src_y = cy - height / 2;

    // SAFETY: GDI screen DC, memory DC and bitmap are created and released deterministically.
    unsafe {
        let hdc_screen = GetDC(None);
        if hdc_screen.is_invalid() {
            return None;
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        if hdc_mem.is_invalid() {
            ReleaseDC(None, hdc_screen);
            return None;
        }
        let h_bitmap = CreateCompatibleBitmap(hdc_screen, width, height);
        if h_bitmap.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(None, hdc_screen);
            return None;
        }
        let h_old = SelectObject(hdc_mem, h_bitmap);
        let _ = BitBlt(
            hdc_mem, 0, 0, width, height, hdc_screen, src_x, src_y, SRCCOPY,
        );

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: (width * height * 4) as u32,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default(); 1],
        };

        let mut raw = vec![0u8; (width * height * 4) as usize];
        GetDIBits(
            hdc_mem,
            h_bitmap,
            0,
            height as u32,
            Some(raw.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, h_old);
        let _ = DeleteObject(h_bitmap);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(None, hdc_screen);

        // BGRA -> RGBA
        let (chunks, _) = raw.as_chunks_mut::<4>();
        for px in chunks {
            px.swap(0, 2);
        }

        Some(LoupeFrame {
            x: cx,
            y: cy,
            width,
            height,
            data: base64::engine::general_purpose::STANDARD.encode(&raw),
        })
    }
}

pub fn get_battery_status() -> BatteryStatus {
    let mut st = SYSTEM_POWER_STATUS::default();
    // SAFETY: Stack-allocated SYSTEM_POWER_STATUS.
    if unsafe { GetSystemPowerStatus(&mut st) }.is_ok() {
        let has_battery = (st.BatteryFlag & 128) == 0 && st.BatteryLifePercent <= 100;
        return BatteryStatus {
            has_battery,
            percent: if has_battery {
                Some(st.BatteryLifePercent)
            } else {
                None
            },
            charging: st.ACLineStatus == 1,
        };
    }
    BatteryStatus {
        has_battery: false,
        percent: None,
        charging: true,
    }
}

pub fn get_ram_percent() -> u8 {
    let mut mem = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: Stack-allocated MEMORYSTATUSEX with dwLength initialized.
    if unsafe { GlobalMemoryStatusEx(&mut mem) }.is_ok() {
        return mem.dwMemoryLoad.min(100) as u8;
    }
    0
}

fn filetime_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

pub fn sample_cpu_times() -> (u64, u64) {
    let (mut idle, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: Stack-allocated FILETIME structs.
    if unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.is_ok() {
        let i = filetime_to_u64(idle);
        let k = filetime_to_u64(kernel);
        let u = filetime_to_u64(user);
        return (i, k + u);
    }
    (0, 0)
}
