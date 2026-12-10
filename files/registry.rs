//! Windows registry read helpers for Carlson Civil.

pub const APP_KEY: &str = "Software\\Carlson\\Carlson Civil";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Carlson Civil";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Carlson Civil") },
        RegValue { name: "Version",     value: String::from("v3.8.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Carlson Civil") },
        RegValue { name: "Publisher",       value: String::from("Carlson") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Carlson Civil\\uninstall.exe\"") },
    ]
}
