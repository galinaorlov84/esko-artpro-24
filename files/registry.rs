//! Windows registry read helpers for Esko Artpro 24.

pub const APP_KEY: &str = "Software\\Esko\\Esko Artpro 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Esko Artpro 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Esko Artpro 24") },
        RegValue { name: "Version",     value: String::from("v4.6.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Esko Artpro 24") },
        RegValue { name: "Publisher",       value: String::from("Esko") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Esko Artpro 24\\uninstall.exe\"") },
    ]
}
