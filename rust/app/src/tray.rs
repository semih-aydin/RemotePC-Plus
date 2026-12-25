use muda::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use std::process::Command;
use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
};

fn is_turkish_locale() -> bool {
    std::env::var("LANG")
        .or_else(|_| std::env::var("LC_ALL"))
        .map(|s| s.to_lowercase().starts_with("tr"))
        .unwrap_or(false)
}

fn t<'a>(en: &'a str, tr: &'a str) -> &'a str {
    if is_turkish_locale() { tr } else { en }
}

fn create_tray_icon_rgba() -> Icon {
    // 32x32 Apple-style squircle + blue signal + white pointer
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= 14.5 {
                if dist >= 13.0 {
                    rgba[idx] = 10;
                    rgba[idx + 1] = 132;
                    rgba[idx + 2] = 255;
                    rgba[idx + 3] = 255;
                } else {
                    rgba[idx] = 28;
                    rgba[idx + 1] = 28;
                    rgba[idx + 2] = 30;
                    rgba[idx + 3] = 255;
                }
            }
        }
    }
    // Simple center white cursor dot/arrow accent
    for y in 10..22 {
        for x in 11..=(11 + (y - 10).min(7)) {
            let idx = (y * size + x) * 4;
            rgba[idx] = 245;
            rgba[idx + 1] = 245;
            rgba[idx + 2] = 247;
            rgba[idx + 3] = 255;
        }
    }
    Icon::from_rgba(rgba, size as u32, size as u32).expect("valid tray icon")
}

pub fn open_control_center(port: u16) {
    let url = format!("http://localhost:{port}/admin");
    let candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    ];
    for browser in candidates {
        if std::path::Path::new(browser).exists()
            && Command::new(browser)
                .arg(format!("--app={url}"))
                .arg("--window-size=1180,760")
                .spawn()
                .is_ok()
        {
            return;
        }
    }
    let _ = Command::new("cmd").args(["/C", "start", "", &url]).spawn();
}

pub fn spawn_tray_thread(
    http_port: u16,
    local_ip: String,
    shutdown_tx: tokio::sync::watch::Sender<bool>,
) {
    std::thread::spawn(move || {
        let menu = Menu::new();
        let status_item = MenuItem::new(format!("RemotePC+ • {local_ip}:{http_port}"), false, None);
        let open_item = MenuItem::new(t("Open Control Center", "Kontrol Merkezini Aç"), true, None);
        let firewall_item = MenuItem::new(
            t("Configure Firewall", "Güvenlik Duvarını Ayarla"),
            true,
            None,
        );
        let startup_item = CheckMenuItem::new(
            t("Start with Windows", "Windows ile Başlat"),
            true,
            is_startup_enabled(),
            None,
        );
        let exit_item = MenuItem::new(t("Quit", "Çıkış"), true, None);

        let _ = menu.append(&status_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&open_item);
        let _ = menu.append(&firewall_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&startup_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&exit_item);

        let icon = create_tray_icon_rgba();
        let Ok(_tray) = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(format!("RemotePC+ ({local_ip}:{http_port})"))
            .with_icon(icon)
            .build()
        else {
            return;
        };

        let open_id = open_item.id().clone();
        let fw_id = firewall_item.id().clone();
        let startup_id = startup_item.id().clone();
        let exit_id = exit_item.id().clone();

        loop {
            // Pump Win32 message queue for tray icon events
            // SAFETY: Standard Win32 message pump for tray window on current thread.
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
                if matches!(ev, TrayIconEvent::DoubleClick { .. }) {
                    open_control_center(http_port);
                }
            }

            while let Ok(ev) = MenuEvent::receiver().try_recv() {
                if ev.id == open_id {
                    open_control_center(http_port);
                } else if ev.id == fw_id {
                    let _ = Command::new("powershell")
                        .args([
                            "-NoProfile",
                            "-Command",
                            "Start-Process 'scripts\\firewall_setup.bat' -Verb RunAs",
                        ])
                        .spawn();
                } else if ev.id == startup_id {
                    let enabled = toggle_startup();
                    startup_item.set_checked(enabled);
                } else if ev.id == exit_id {
                    let _ = shutdown_tx.send(true);
                    return;
                }
            }

            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    });
}

fn is_startup_enabled() -> bool {
    Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "RemotePCPlus",
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn toggle_startup() -> bool {
    if is_startup_enabled() {
        let _ = Command::new("reg")
            .args([
                "delete",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "RemotePCPlus",
                "/f",
            ])
            .output();
        false
    } else if let Ok(exe) = std::env::current_exe() {
        let val = format!("\"{}\"", exe.display());
        let _ = Command::new("reg")
            .args([
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "RemotePCPlus",
                "/t",
                "REG_SZ",
                "/d",
                &val,
                "/f",
            ])
            .output();
        true
    } else {
        false
    }
}
