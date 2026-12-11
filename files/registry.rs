//! Windows registry read helpers for Squirrel Sql.

pub const APP_KEY: &str = "Software\\Squirrel\\Squirrel Sql";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Squirrel Sql";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Squirrel Sql") },
        RegValue { name: "Version",     value: String::from("v3.6.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Squirrel Sql") },
        RegValue { name: "Publisher",       value: String::from("Squirrel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Squirrel Sql\\uninstall.exe\"") },
    ]
}
