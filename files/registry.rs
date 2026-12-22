//! Windows registry read helpers for Confident Ai.

pub const APP_KEY: &str = "Software\\Confident\\Confident Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Confident Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Confident Ai") },
        RegValue { name: "Version",     value: String::from("v2.9.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Confident Ai") },
        RegValue { name: "Publisher",       value: String::from("Confident") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Confident Ai\\uninstall.exe\"") },
    ]
}
