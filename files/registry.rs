//! Windows registry read helpers for Bentley Contextcapture.

pub const APP_KEY: &str = "Software\\Bentley\\Bentley Contextcapture";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bentley Contextcapture";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bentley Contextcapture") },
        RegValue { name: "Version",     value: String::from("v1.3.28") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bentley Contextcapture") },
        RegValue { name: "Publisher",       value: String::from("Bentley") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bentley Contextcapture\\uninstall.exe\"") },
    ]
}
