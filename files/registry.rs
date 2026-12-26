//! Windows registry read helpers for Noteburner Apple Music Converter.

pub const APP_KEY: &str = "Software\\Noteburner\\Noteburner Apple Music Converter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Noteburner Apple Music Converter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Noteburner Apple Music Converter") },
        RegValue { name: "Version",     value: String::from("v2.8.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Noteburner Apple Music Converter") },
        RegValue { name: "Publisher",       value: String::from("Noteburner") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Noteburner Apple Music Converter\\uninstall.exe\"") },
    ]
}
