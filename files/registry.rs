//! Windows registry read helpers for Loom Enterprise.

pub const APP_KEY: &str = "Software\\Loom\\Loom Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Loom Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Loom Enterprise") },
        RegValue { name: "Version",     value: String::from("v2.3.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Loom Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Loom") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Loom Enterprise\\uninstall.exe\"") },
    ]
}
