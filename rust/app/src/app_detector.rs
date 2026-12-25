use crate::win32;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextState {
    pub context: String,
    pub process_name: String,
    pub window_title: String,
}

pub struct AppDetector {
    pub state: ContextState,
    rules: HashMap<String, String>,
}

impl AppDetector {
    pub fn new(rules: HashMap<String, String>) -> Self {
        Self {
            state: ContextState {
                context: "desktop".to_string(),
                process_name: String::new(),
                window_title: String::new(),
            },
            rules,
        }
    }

    pub fn set_rules(&mut self, rules: HashMap<String, String>) {
        self.rules = rules;
    }

    pub fn check_active_app(&mut self) -> Option<ContextState> {
        let info = win32::get_active_window_info();
        let proc_lower = info.process_name.to_lowercase();
        let title_lower = info.title.to_lowercase();

        let mut detected = "desktop".to_string();

        for (key, ctx) in &self.rules {
            if proc_lower.contains(&key.to_lowercase()) {
                detected = ctx.clone();
                break;
            }
        }

        if detected == "desktop" {
            if title_lower.contains("youtube")
                || title_lower.contains("spotify")
                || title_lower.contains("soundcloud")
                || title_lower.contains("vlc media player")
            {
                detected = "media".to_string();
            } else if title_lower.contains("powerpoint")
                || title_lower.contains("slides")
                || title_lower.contains("sunum")
                || title_lower.contains("presentation")
            {
                detected = "presentation".to_string();
            } else if title_lower.contains("google chrome")
                || title_lower.contains("edge")
                || title_lower.contains("mozilla firefox")
            {
                detected = "browser".to_string();
            } else if title_lower.contains("visual studio code")
                || title_lower.contains(".js")
                || title_lower.contains(".rs")
                || title_lower.contains(".cpp")
                || title_lower.contains(".py")
            {
                detected = "code".to_string();
            }
        }

        if detected != self.state.context
            || proc_lower != self.state.process_name
            || info.title != self.state.window_title
        {
            self.state = ContextState {
                context: detected,
                process_name: proc_lower,
                window_title: info.title,
            };
            return Some(self.state.clone());
        }

        None
    }
}
