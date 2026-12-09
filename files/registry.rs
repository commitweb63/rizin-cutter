//! Windows registry read helpers for Rizin Cutter.

pub const APP_KEY: &str = "Software\\Rizin\\Rizin Cutter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rizin Cutter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rizin Cutter") },
        RegValue { name: "Version",     value: String::from("v3.8.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rizin Cutter") },
        RegValue { name: "Publisher",       value: String::from("Rizin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rizin Cutter\\uninstall.exe\"") },
    ]
}
