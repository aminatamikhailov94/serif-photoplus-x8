//! Windows registry read helpers for Serif Photoplus X8.

pub const APP_KEY: &str = "Software\\Serif\\Serif Photoplus X8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Serif Photoplus X8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Serif Photoplus X8") },
        RegValue { name: "Version",     value: String::from("v2.4.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Serif Photoplus X8") },
        RegValue { name: "Publisher",       value: String::from("Serif") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Serif Photoplus X8\\uninstall.exe\"") },
    ]
}
