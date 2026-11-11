//! Windows registry read helpers for Mcdsp E670 V7.

pub const APP_KEY: &str = "Software\\Mcdsp\\Mcdsp E670 V7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mcdsp E670 V7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mcdsp E670 V7") },
        RegValue { name: "Version",     value: String::from("v3.1.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mcdsp E670 V7") },
        RegValue { name: "Publisher",       value: String::from("Mcdsp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mcdsp E670 V7\\uninstall.exe\"") },
    ]
}
