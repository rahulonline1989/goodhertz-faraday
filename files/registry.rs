//! Windows registry read helpers for Goodhertz Faraday.

pub const APP_KEY: &str = "Software\\Goodhertz\\Goodhertz Faraday";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goodhertz Faraday";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goodhertz Faraday") },
        RegValue { name: "Version",     value: String::from("v3.4.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goodhertz Faraday") },
        RegValue { name: "Publisher",       value: String::from("Goodhertz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goodhertz Faraday\\uninstall.exe\"") },
    ]
}
