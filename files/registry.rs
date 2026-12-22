//! Windows registry read helpers for Openlit.

pub const APP_KEY: &str = "Software\\Openlit\\Openlit";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Openlit";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Openlit") },
        RegValue { name: "Version",     value: String::from("v3.9.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Openlit") },
        RegValue { name: "Publisher",       value: String::from("Openlit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Openlit\\uninstall.exe\"") },
    ]
}
