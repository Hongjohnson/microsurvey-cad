//! Windows registry read helpers for Microsurvey Cad.

pub const APP_KEY: &str = "Software\\Microsurvey\\Microsurvey Cad";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Microsurvey Cad";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Microsurvey Cad") },
        RegValue { name: "Version",     value: String::from("v4.4.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Microsurvey Cad") },
        RegValue { name: "Publisher",       value: String::from("Microsurvey") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Microsurvey Cad\\uninstall.exe\"") },
    ]
}
