//! Windows registry read helpers for Tracktion Retromod.

pub const APP_KEY: &str = "Software\\Tracktion\\Tracktion Retromod";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tracktion Retromod";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tracktion Retromod") },
        RegValue { name: "Version",     value: String::from("v1.3.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tracktion Retromod") },
        RegValue { name: "Publisher",       value: String::from("Tracktion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tracktion Retromod\\uninstall.exe\"") },
    ]
}
