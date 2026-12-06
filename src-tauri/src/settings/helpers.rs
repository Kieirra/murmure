pub fn normalize_result_panel_mode(mode: &str) -> &'static str {
    match mode {
        "off" => "off",
        "command_llm" => "command_llm",
        "all" => "all",
        _ => "command",
    }
}

pub fn normalize_theme(theme: &str) -> &'static str {
    match theme {
        "system" => "system",
        "light" => "light",
        _ => "dark",
    }
}

pub fn normalize_auto_submit_key(key: &str) -> &'static str {
    match key {
        "enter" => "enter",
        "ctrl_enter" => "ctrl_enter",
        _ => "off",
    }
}

pub fn migrate_legacy_paste_method(settings: &mut serde_json::Value) {
    let Some(object) = settings.as_object_mut() else {
        return;
    };
    if matches!(
        object
            .get("paste_method")
            .and_then(serde_json::Value::as_str),
        Some("none" | "None")
    ) {
        object.insert("paste_method".to_string(), "ctrl_v".into());
        object.insert("auto_insert".to_string(), false.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_result_panel_modes_are_kept() {
        for mode in ["off", "command", "command_llm", "all"] {
            assert_eq!(normalize_result_panel_mode(mode), mode);
        }
    }

    #[test]
    fn unknown_result_panel_modes_fall_back_to_command() {
        for mode in ["commands", "", "Commands"] {
            assert_eq!(normalize_result_panel_mode(mode), "command");
        }
    }

    #[test]
    fn valid_themes_are_kept() {
        for theme in ["system", "dark", "light"] {
            assert_eq!(normalize_theme(theme), theme);
        }
    }

    #[test]
    fn unknown_themes_fall_back_to_dark() {
        for theme in ["purple", "", "Dark"] {
            assert_eq!(normalize_theme(theme), "dark");
        }
    }

    #[test]
    fn should_keep_the_submit_key_when_value_is_supported() {
        for key in ["off", "enter", "ctrl_enter"] {
            assert_eq!(normalize_auto_submit_key(key), key);
        }
    }

    #[test]
    fn should_fall_back_to_off_when_submit_key_is_unknown() {
        for key in ["cmd_enter", "", "Enter"] {
            assert_eq!(normalize_auto_submit_key(key), "off");
        }
    }
}
