use crate::win32;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryMagnetism {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_resistance")]
    pub resistance: i32,
    #[serde(default = "default_breakthrough")]
    pub breakthrough_velocity: f64,
}

impl Default for BoundaryMagnetism {
    fn default() -> Self {
        Self {
            enabled: true,
            resistance: 15,
            breakthrough_velocity: 25.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MonitorProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dpi: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceleration: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecuritySettings {
    #[serde(default)]
    pub pin_auth_enabled: bool,
    #[serde(default = "default_pin")]
    pub pin: String,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            pin_auth_enabled: false,
            pin: "1234".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_http_port")]
    pub http_port: u16,
    #[serde(default = "default_https_port")]
    pub https_port: u16,
    #[serde(default = "default_dpi")]
    pub default_dpi: f64,
    #[serde(default = "default_velocity_curve")]
    pub velocity_curve: f64,
    #[serde(default = "default_dead_zone")]
    pub dead_zone: f64,
    #[serde(default)]
    pub boundary_magnetism: BoundaryMagnetism,
    #[serde(default)]
    pub per_monitor_profiles: HashMap<String, MonitorProfile>,
    #[serde(default)]
    pub custom_macros: Vec<serde_json::Value>,
    #[serde(default)]
    pub app_context_rules: HashMap<String, String>,
    #[serde(default)]
    pub security: SecuritySettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            http_port: 5000,
            https_port: 5443,
            default_dpi: 1.5,
            velocity_curve: 1.8,
            dead_zone: 0.05,
            boundary_magnetism: BoundaryMagnetism::default(),
            per_monitor_profiles: HashMap::new(),
            custom_macros: Vec::new(),
            app_context_rules: HashMap::new(),
            security: SecuritySettings::default(),
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_resistance() -> i32 {
    15
}
fn default_breakthrough() -> f64 {
    25.0
}
fn default_pin() -> String {
    "1234".to_string()
}
fn default_http_port() -> u16 {
    5000
}
fn default_https_port() -> u16 {
    5443
}
fn default_dpi() -> f64 {
    1.5
}
fn default_velocity_curve() -> f64 {
    1.8
}
fn default_dead_zone() -> f64 {
    0.05
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: i32,
    pub handle: isize,
    pub name: String,
    pub device_name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_primary: bool,
    pub dpi: f64,
    pub acceleration: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveResult {
    pub dx: f64,
    pub dy: f64,
    pub current_monitor_id: i32,
    pub boundary_hit: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpResult {
    pub success: bool,
    pub monitor_id: i32,
    pub x: i32,
    pub y: i32,
}

pub struct MonitorManager {
    pub monitors: Vec<MonitorInfo>,
    pub settings: Settings,
    frac_x: f64,
    frac_y: f64,
}

impl MonitorManager {
    pub fn new() -> Self {
        let mut mgr = Self {
            monitors: Vec::new(),
            settings: Self::load_settings_from_disk(),
            frac_x: 0.0,
            frac_y: 0.0,
        };
        mgr.refresh_monitors();
        mgr
    }

    pub fn load_settings_from_disk() -> Settings {
        match fs::read_to_string("./settings.json") {
            Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
            Err(_) => Settings::default(),
        }
    }

    pub fn refresh_monitors(&mut self) -> &[MonitorInfo] {
        let raw = win32::enumerate_monitors();
        let mut found = Vec::with_capacity(raw.len());

        for (idx, m) in raw.into_iter().enumerate() {
            let mon_id = (idx + 1) as i32;
            let key = mon_id.to_string();
            let prof = self.settings.per_monitor_profiles.get(&key);

            let name = prof
                .and_then(|p| p.name.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    if m.device_name.is_empty() {
                        format!("Monitor {mon_id}")
                    } else {
                        m.device_name.clone()
                    }
                });

            found.push(MonitorInfo {
                id: mon_id,
                handle: m.handle,
                name,
                device_name: m.device_name,
                x: m.x,
                y: m.y,
                width: m.width,
                height: m.height,
                is_primary: m.is_primary,
                dpi: prof
                    .and_then(|p| p.dpi)
                    .unwrap_or(self.settings.default_dpi),
                acceleration: prof.and_then(|p| p.acceleration).unwrap_or(1.2),
            });
        }

        if found.is_empty() {
            found.push(MonitorInfo {
                id: 1,
                handle: 0,
                name: "Default Display".to_string(),
                device_name: "DISPLAY1".to_string(),
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                is_primary: true,
                dpi: 1.5,
                acceleration: 1.2,
            });
        }

        self.monitors = found;
        &self.monitors
    }

    pub fn get_current_monitor(&self, cursor_x: i32, cursor_y: i32) -> Option<&MonitorInfo> {
        if self.monitors.is_empty() {
            return None;
        }
        for mon in &self.monitors {
            if cursor_x >= mon.x
                && cursor_x < (mon.x + mon.width)
                && cursor_y >= mon.y
                && cursor_y < (mon.y + mon.height)
            {
                return Some(mon);
            }
        }
        self.monitors.first()
    }

    pub fn process_movement(&mut self, raw_dx: f64, raw_dy: f64) -> MoveResult {
        let (cur_x, cur_y) = win32::get_cursor_pos();
        let cur_mon = self.get_current_monitor(cur_x, cur_y).cloned();

        let dpi = cur_mon
            .as_ref()
            .map(|m| m.dpi)
            .unwrap_or(self.settings.default_dpi);
        let accel = cur_mon.as_ref().map(|m| m.acceleration).unwrap_or(1.2);

        let speed = raw_dx.hypot(raw_dy);
        let mut multiplier = dpi;
        if speed > 5.0 {
            multiplier *= (speed / 5.0).powf(accel - 1.0);
        }

        let mut final_dx = raw_dx * multiplier;
        let mut final_dy = raw_dy * multiplier;
        let mut boundary_hit = false;

        if self.settings.boundary_magnetism.enabled
            && let Some(ref cm) = cur_mon
        {
            let mag = &self.settings.boundary_magnetism;
            let next_x = (cur_x as f64 + final_dx).round() as i32;
            let next_y = (cur_y as f64 + final_dy).round() as i32;

            let at_left = cur_x <= cm.x + mag.resistance && final_dx < 0.0;
            let at_right = cur_x >= cm.x + cm.width - mag.resistance && final_dx > 0.0;
            let at_top = cur_y <= cm.y + mag.resistance && final_dy < 0.0;
            let at_bottom = cur_y >= cm.y + cm.height - mag.resistance && final_dy > 0.0;

            if let Some(target_mon) = self.get_current_monitor(next_x, next_y)
                && target_mon.id != cm.id
                && speed < mag.breakthrough_velocity
            {
                if at_left || at_right {
                    final_dx *= 0.15;
                }
                if at_top || at_bottom {
                    final_dy *= 0.15;
                }
                boundary_hit = true;
            }
        }

        let total_dx = final_dx + self.frac_x;
        let total_dy = final_dy + self.frac_y;
        let move_x = total_dx.trunc() as i32;
        let move_y = total_dy.trunc() as i32;
        self.frac_x = total_dx - move_x as f64;
        self.frac_y = total_dy - move_y as f64;

        if move_x != 0 || move_y != 0 {
            win32::move_mouse_relative(move_x, move_y);
        }

        MoveResult {
            dx: final_dx,
            dy: final_dy,
            current_monitor_id: cur_mon.map(|m| m.id).unwrap_or(1),
            boundary_hit,
        }
    }

    pub fn jump_to_monitor(&self, target_id: i32) -> Option<JumpResult> {
        let mon = self.monitors.iter().find(|m| m.id == target_id)?;
        let center_x = mon.x + mon.width / 2;
        let center_y = mon.y + mon.height / 2;
        win32::set_cursor_pos(center_x as f64, center_y as f64);
        Some(JumpResult {
            success: true,
            monitor_id: mon.id,
            x: center_x,
            y: center_y,
        })
    }
}
