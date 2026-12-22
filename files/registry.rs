//! Windows registry read helpers for Openai Evals.

pub const APP_KEY: &str = "Software\\Openai\\Openai Evals";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Openai Evals";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Openai Evals") },
        RegValue { name: "Version",     value: String::from("v1.4.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Openai Evals") },
        RegValue { name: "Publisher",       value: String::from("Openai") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Openai Evals\\uninstall.exe\"") },
    ]
}
