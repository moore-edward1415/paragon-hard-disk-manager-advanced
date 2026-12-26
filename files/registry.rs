//! Windows registry read helpers for Paragon Hard Disk Manager Advanced.

pub const APP_KEY: &str = "Software\\Paragon\\Paragon Hard Disk Manager Advanced";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Paragon Hard Disk Manager Advanced";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Paragon Hard Disk Manager Advanced") },
        RegValue { name: "Version",     value: String::from("v1.6.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Paragon Hard Disk Manager Advanced") },
        RegValue { name: "Publisher",       value: String::from("Paragon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Paragon Hard Disk Manager Advanced\\uninstall.exe\"") },
    ]
}
