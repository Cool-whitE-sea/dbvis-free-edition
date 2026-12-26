//! Windows registry read helpers for Dbvis Free Edition.

pub const APP_KEY: &str = "Software\\Dbvis\\Dbvis Free Edition";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dbvis Free Edition";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dbvis Free Edition") },
        RegValue { name: "Version",     value: String::from("v4.2.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dbvis Free Edition") },
        RegValue { name: "Publisher",       value: String::from("Dbvis") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dbvis Free Edition\\uninstall.exe\"") },
    ]
}
