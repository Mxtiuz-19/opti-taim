use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "OptiTaim";

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

#[tauri::command]
pub async fn pick_exe_file() -> Result<Option<String>, String> {
    tauri::async_runtime
        ::spawn_blocking(|| {
            let script =
                r#"
Add-Type -AssemblyName System.Windows.Forms
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = 'Seleccionar programa (.exe)'
$dlg.Filter = 'Ejecutables (*.exe)|*.exe'
$dlg.Multiselect = $false
if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
    Write-Output ([System.IO.Path]::GetFileName($dlg.FileName).ToLower())
}
"#;
            let out = hidden_cmd("powershell")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-STA",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    script,
                ])
                .output()
                .map_err(|e| format!("No se pudo abrir el selector: {}", e))?;

            let selected = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if selected.is_empty() {
                Ok(None)
            } else {
                Ok(Some(selected))
            }
        }).await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn get_run_on_startup() -> Result<bool, String> {
    let out = hidden_cmd("reg")
        .args(["query", RUN_KEY, "/v", RUN_NAME])
        .output()
        .map_err(|e| e.to_string())?;

    Ok(out.status.success())
}

#[tauri::command]
pub fn set_run_on_startup(enabled: bool, minimized: Option<bool>) -> Result<(), String> {
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = if minimized.unwrap_or(false) {
            format!("\"{}\" --minimized", exe.display())
        } else {
            format!("\"{}\"", exe.display())
        };

        let out = hidden_cmd("reg")
            .args(["add", RUN_KEY, "/v", RUN_NAME, "/t", "REG_SZ", "/d", &val, "/f"])
            .output()
            .map_err(|e| e.to_string())?;

        if !out.status.success() {
            return Err("No se pudo registrar en el inicio de Windows.".to_string());
        }
    } else {
        let _ = hidden_cmd("reg").args(["delete", RUN_KEY, "/v", RUN_NAME, "/f"]).output();
    }
    Ok(())
}

#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub async fn check_update_available(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    Ok(update.map(|u| u.version))
}

#[tauri::command]
pub async fn install_available_update(app: tauri::AppHandle) -> Result<String, String> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        return Ok("Ya tienes la última versión.".to_string());
    };
    crate::fps::stop_fps_monitor();
    let _ = hidden_cmd("taskkill").args(["/F", "/IM", "PresentMon.exe"]).output();
    let _version = update.version.clone();
    update
        .download_and_install(
            |_, _| {},
            || {}
        ).await
        .map_err(|e| e.to_string())?;
    app.restart();
}
