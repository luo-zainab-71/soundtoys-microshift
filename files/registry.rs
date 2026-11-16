//! Windows registry read helpers for Soundtoys Microshift.

pub const APP_KEY: &str = "Software\\Soundtoys\\Soundtoys Microshift";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundtoys Microshift";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundtoys Microshift") },
        RegValue { name: "Version",     value: String::from("v1.3.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundtoys Microshift") },
        RegValue { name: "Publisher",       value: String::from("Soundtoys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundtoys Microshift\\uninstall.exe\"") },
    ]
}
