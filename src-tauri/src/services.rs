use serde::Serialize;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Serialize)]
pub struct ServiceItem {
    pub name: String,
    pub display_name: String,
    pub status: String,
    pub start_type: String,
}

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

#[tauri::command]
pub async fn get_services() -> Result<Vec<ServiceItem>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let script = r#"
            Get-Service |
            Select-Object Name, DisplayName, @{Name='Status';Expression={$_.Status.ToString()}}, @{Name='StartType';Expression={$_.StartType.ToString()}} |
            Sort-Object DisplayName |
            ConvertTo-Json -Compress
        "#;

        let out = hidden_cmd("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
            .output()
            .map_err(|e| format!("Error ejecutando PowerShell: {}", e))?;

        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }

        let json_str = String::from_utf8_lossy(&out.stdout);
        let parsed: serde_json::Value =
            serde_json::from_str(&json_str).map_err(|e| format!("Error leyendo JSON: {}", e))?;

        let mut list = Vec::new();
        if let Some(arr) = parsed.as_array() {
            for item in arr {
                let name = item.get("Name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let display_name = item
                    .get("DisplayName")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&name)
                    .to_string();
                let status = item.get("Status").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let start_type = item
                    .get("StartType")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if !name.is_empty() {
                    list.push(ServiceItem {
                        name,
                        display_name,
                        status,
                        start_type,
                    });
                }
            }
        }

        Ok(list)
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn set_service_state(name: String, action: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cmd_str = match action.as_str() {
            "start" => "start",
            "stop" => "stop",
            _ => return Err("Acción inválida.".to_string()),
        };

        let out = hidden_cmd("sc")
            .args([cmd_str, &name])
            .output()
            .map_err(|e| format!("Error ejecutando sc: {}", e))?;

        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
            return Err(if msg.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_string()
            } else {
                msg
            });
        }

        Ok(if cmd_str == "start" {
            format!("Servicio {} iniciado.", name)
        } else {
            format!("Servicio {} detenido.", name)
        })
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn set_service_start_type(name: String, start_type: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let sc_type = match start_type.as_str() {
            "Automatic" => "auto",
            "Manual" => "demand",
            "Disabled" => "disabled",
            _ => return Err("Tipo de inicio inválido.".to_string()),
        };

        let out = hidden_cmd("sc")
            .args(["config", &name, "start=", sc_type])
            .output()
            .map_err(|e| format!("Error ejecutando sc config: {}", e))?;

        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
            return Err(if msg.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_string()
            } else {
                msg
            });
        }

        Ok(format!("Inicio de {} cambiado a {}.", name, start_type))
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}
