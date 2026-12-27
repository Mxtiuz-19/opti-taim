use serde::Serialize;
use std::collections::HashMap;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Serialize)]
pub struct StartupItem {
    pub name: String,
    pub command: String,
    pub scope: String,
    pub enabled: bool,
}

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

fn read_reg_run(root: &str) -> Vec<(String, String)> {
    let path = format!(r"{}\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", root);
    let Ok(out) = hidden_cmd("reg").args(["query", &path]).output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut items = Vec::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("HKEY_") {
            continue;
        }
        let parts: Vec<&str> = trimmed.splitn(3, "    ").collect();
        if parts.len() == 3 {
            let name = parts[0].trim().to_string();
            let reg_type = parts[1].trim();
            let command = parts[2].trim().to_string();
            if reg_type.starts_with("REG_") && !name.is_empty() {
                items.push((name, command));
            }
        }
    }
    items
}

fn read_approved_map(root: &str) -> HashMap<String, bool> {
    let path = format!(
        r"{}\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        root
    );
    let mut map = HashMap::new();
    let Ok(out) = hidden_cmd("reg").args(["query", &path]).output() else {
        return map;
    };
    let text = String::from_utf8_lossy(&out.stdout);

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("HKEY_") {
            continue;
        }
        let parts: Vec<&str> = trimmed.splitn(3, "    ").collect();
        if parts.len() == 3 && parts[1].trim() == "REG_BINARY" {
            let name = parts[0].trim().to_string();
            let hex = parts[2].trim().to_uppercase();
            let enabled = !hex.starts_with("03");
            map.insert(name.to_lowercase(), enabled);
        }
    }
    map
}

#[tauri::command]
pub async fn get_startup_items() -> Result<Vec<StartupItem>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut result = Vec::new();

        for root in ["HKCU", "HKLM"] {
            let approved = read_approved_map(root);
            for (name, command) in read_reg_run(root) {
                let enabled = *approved.get(&name.to_lowercase()).unwrap_or(&true);
                result.push(StartupItem {
                    name,
                    command,
                    scope: root.to_string(),
                    enabled,
                });
            }
        }

        result.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(result)
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn set_startup_enabled(
    scope: String,
    name: String,
    enabled: bool,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if scope != "HKCU" && scope != "HKLM" {
            return Err("Ámbito inválido.".to_string());
        }

        let path = format!(
            r"{}\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            scope
        );
        let data = if enabled {
            "020000000000000000000000"
        } else {
            "030000000000000000000000"
        };

        let out = hidden_cmd("reg")
            .args([
                "add",
                &path,
                "/v",
                &name,
                "/t",
                "REG_BINARY",
                "/d",
                data,
                "/f",
            ])
            .output()
            .map_err(|e| format!("Error ejecutando reg: {}", e))?;

        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }

        Ok(format!(
            "{} {}",
            name,
            if enabled {
                "habilitado al inicio."
            } else {
                "deshabilitado al inicio."
            }
        ))
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}
