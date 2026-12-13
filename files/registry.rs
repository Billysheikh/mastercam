//! Windows registry read helpers for Mastercam.

pub const APP_KEY: &str = "Software\\Mastercam\\Mastercam";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mastercam";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mastercam") },
        RegValue { name: "Version",     value: String::from("v4.5.14") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mastercam") },
        RegValue { name: "Publisher",       value: String::from("Mastercam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mastercam\\uninstall.exe\"") },
    ]
}
