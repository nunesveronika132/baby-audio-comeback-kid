//! Windows registry read helpers for Baby Audio Comeback Kid.

pub const APP_KEY: &str = "Software\\Baby\\Baby Audio Comeback Kid";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Baby Audio Comeback Kid";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Baby Audio Comeback Kid") },
        RegValue { name: "Version",     value: String::from("v4.2.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Baby Audio Comeback Kid") },
        RegValue { name: "Publisher",       value: String::from("Baby") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Baby Audio Comeback Kid\\uninstall.exe\"") },
    ]
}
