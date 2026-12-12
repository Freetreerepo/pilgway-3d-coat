//! Windows registry read helpers for Pilgway 3D Coat.

pub const APP_KEY: &str = "Software\\Pilgway\\Pilgway 3D Coat";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pilgway 3D Coat";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pilgway 3D Coat") },
        RegValue { name: "Version",     value: String::from("v3.8.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pilgway 3D Coat") },
        RegValue { name: "Publisher",       value: String::from("Pilgway") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pilgway 3D Coat\\uninstall.exe\"") },
    ]
}
