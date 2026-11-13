//! Windows registry read helpers for Grasshopper 3D.

pub const APP_KEY: &str = "Software\\Grasshopper\\Grasshopper 3D";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Grasshopper 3D";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Grasshopper 3D") },
        RegValue { name: "Version",     value: String::from("v2.2.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Grasshopper 3D") },
        RegValue { name: "Publisher",       value: String::from("Grasshopper") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Grasshopper 3D\\uninstall.exe\"") },
    ]
}
