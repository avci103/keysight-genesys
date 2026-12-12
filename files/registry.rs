//! Windows registry read helpers for Keysight Genesys.

pub const APP_KEY: &str = "Software\\Keysight\\Keysight Genesys";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Keysight Genesys";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Keysight Genesys") },
        RegValue { name: "Version",     value: String::from("v2.7.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Keysight Genesys") },
        RegValue { name: "Publisher",       value: String::from("Keysight") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Keysight Genesys\\uninstall.exe\"") },
    ]
}
