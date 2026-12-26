//! Windows registry read helpers for Peazip Portable 9 9.

pub const APP_KEY: &str = "Software\\Peazip\\Peazip Portable 9 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Peazip Portable 9 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Peazip Portable 9 9") },
        RegValue { name: "Version",     value: String::from("v3.6.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Peazip Portable 9 9") },
        RegValue { name: "Publisher",       value: String::from("Peazip") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Peazip Portable 9 9\\uninstall.exe\"") },
    ]
}
