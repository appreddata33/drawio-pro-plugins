//! Windows registry read helpers for Drawio Pro Plugins.

pub const APP_KEY: &str = "Software\\Drawio\\Drawio Pro Plugins";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Drawio Pro Plugins";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Drawio Pro Plugins") },
        RegValue { name: "Version",     value: String::from("v3.8.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Drawio Pro Plugins") },
        RegValue { name: "Publisher",       value: String::from("Drawio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Drawio Pro Plugins\\uninstall.exe\"") },
    ]
}
