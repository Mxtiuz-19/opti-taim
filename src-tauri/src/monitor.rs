use serde::Serialize;
use std::collections::HashMap;
use std::process::Command;
use std::sync::Mutex;
use sysinfo::{ Disks, ProcessesToUpdate, System };
use tauri::Manager;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub struct AppState {
    pub sys: Mutex<System>,
    pub disks: Mutex<Disks>,
    pub icon_cache: Mutex<HashMap<String, Option<String>>>,
}

#[derive(Serialize)]
pub struct SystemStats {
    cpu_usage: f32,
    cpu_brand: String,
    cpu_cores: usize,
    ram_used_gb: f64,
    ram_total_gb: f64,
    ram_percent: f32,
    disk_used_percent: f32,
    disk_used_gb: f64,
    disk_free_gb: f64,
    disk_total_gb: f64,
    os_name: String,
    uptime_secs: u64,
}

#[derive(Serialize)]
pub struct ProcessInfo {
    pid: u32,
    name: String,
    exe_path: String,
    memory_mb: f64,
    cpu_usage: f32,
    priority: String,
}

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

fn get_priority_map() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    if
        let Ok(out) = hidden_cmd("wmic")
            .args(["process", "get", "ProcessId,Priority", "/format:csv"])
            .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let parts: Vec<&str> = line.trim().split(',').collect();
                if parts.len() == 3 {
                    if let (Ok(prio), Ok(pid)) = (parts[1].parse::<u32>(), parts[2].parse::<u32>()) {
                        let label = match prio {
                            4 => "Idle",
                            6 => "BelowNormal",
                            8 => "Normal",
                            10 => "AboveNormal",
                            13 | 24 => "High",
                            _ => "Normal",
                        };
                        map.insert(pid, label.to_string());
                    }
                }
            }
        }
    }
    map
}

#[tauri::command]
pub async fn get_system_stats(app: tauri::AppHandle) -> Result<SystemStats, String> {
    tauri::async_runtime
        ::spawn_blocking(move || {
            let state = app.state::<AppState>();
            let mut sys = state.sys.lock().map_err(|_| "Estado ocupado".to_string())?;
            sys.refresh_cpu_usage();
            sys.refresh_memory();

            let cpu_usage = sys.global_cpu_usage();
            let cpu_cores = sys.cpus().len();
            let cpu_brand = sys
                .cpus()
                .first()
                .map(|c| c.brand().trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Procesador x64".to_string());

            let ram_used = (sys.used_memory() as f64) / 1_073_741_824.0;
            let ram_total = (sys.total_memory() as f64) / 1_073_741_824.0;
            let ram_percent = if ram_total > 0.0 {
                ((ram_used / ram_total) * 100.0) as f32
            } else {
                0.0
            };
            drop(sys);

            let mut disks = state.disks.lock().map_err(|_| "Disco ocupado".to_string())?;
            disks.refresh(true);

            let (mut disk_used_percent, mut disk_used_gb, mut disk_free_gb, mut disk_total_gb) = (
                0.0, 0.0, 0.0, 0.0,
            );
            if let Some(disk) = disks.first() {
                let total = disk.total_space() as f64;
                let available = disk.available_space() as f64;
                let used = (total - available).max(0.0);
                disk_total_gb = total / 1_073_741_824.0;
                disk_free_gb = available / 1_073_741_824.0;
                disk_used_gb = used / 1_073_741_824.0;
                if total > 0.0 {
                    disk_used_percent = ((used / total) * 100.0) as f32;
                }
            }

            let os_name = format!(
                "{} {}",
                System::name().unwrap_or_else(|_| "Windows".to_string()),
                System::os_version().unwrap_or_default()
            )
                .trim()
                .to_string();

            Ok(SystemStats {
                cpu_usage,
                cpu_brand,
                cpu_cores,
                ram_used_gb: ram_used,
                ram_total_gb: ram_total,
                ram_percent,
                disk_used_percent,
                disk_used_gb,
                disk_free_gb,
                disk_total_gb,
                os_name,
                uptime_secs: System::uptime().unwrap_or(0),
            })
        }).await
        .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn get_processes(app: tauri::AppHandle) -> Result<Vec<ProcessInfo>, String> {
    tauri::async_runtime
        ::spawn_blocking(move || {
            let priorities = get_priority_map();
            let state = app.state::<AppState>();
            let mut sys = state.sys.lock().map_err(|_| "Estado ocupado".to_string())?;
            sys.refresh_processes(ProcessesToUpdate::All, true);

            let mut list: Vec<ProcessInfo> = sys
                .processes()
                .iter()
                .map(|(pid, proc_)| {
                    let id = pid.as_u32();
                    ProcessInfo {
                        pid: id,
                        name: proc_.name().to_string_lossy().to_string(),
                        exe_path: proc_
                            .exe()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default(),
                        memory_mb: (proc_.memory() as f64) / 1_048_576.0,
                        cpu_usage: proc_.cpu_usage(),
                        priority: priorities
                            .get(&id)
                            .cloned()
                            .unwrap_or_else(|| "Normal".to_string()),
                    }
                })
                .filter(|p| p.memory_mb > 1.0)
                .collect();

            list.sort_by(|a, b| {
                b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal)
            });
            list.truncate(120);
            Ok(list)
        }).await
        .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn get_process_icon(
    exe_path: String,
    app: tauri::AppHandle
) -> Result<Option<String>, String> {
    if exe_path.is_empty() {
        return Ok(None);
    }

    tauri::async_runtime
        ::spawn_blocking(move || {
            let state = app.state::<AppState>();
            {
                let cache = state.icon_cache.lock().map_err(|_| "Cache ocupada".to_string())?;
                if let Some(cached) = cache.get(&exe_path) {
                    return Ok(cached.clone());
                }
            }

            let safe_path = exe_path.replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName System.Drawing; \
             $ico = [System.Drawing.Icon]::ExtractAssociatedIcon('{safe_path}'); \
             if ($ico) {{ \
               $bmp = $ico.ToBitmap(); \
               $ms = New-Object System.IO.MemoryStream; \
               $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png); \
               [Convert]::ToBase64String($ms.ToArray()); \
             }}"
            );

            let result = match
                hidden_cmd("powershell")
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                    .output()
            {
                Ok(out) if out.status.success() => {
                    let b64 = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if b64.is_empty() {
                        None
                    } else {
                        Some(format!("data:image/png;base64,{}", b64))
                    }
                }
                _ => None,
            };

            let mut cache = state.icon_cache.lock().map_err(|_| "Cache ocupada".to_string())?;
            cache.insert(exe_path, result.clone());
            Ok(result)
        }).await
        .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn set_process_priority(pid: u32, priority: String) -> Result<String, String> {
    tauri::async_runtime
        ::spawn_blocking(move || {
            let valid = matches!(
                priority.as_str(),
                "Idle" | "BelowNormal" | "Normal" | "AboveNormal" | "High"
            );
            if !valid {
                return Err("Prioridad no válida.".to_string());
            }

            let script = format!(
                "$p = Get-Process -Id {} -ErrorAction Stop; $p.PriorityClass = '{}'",
                pid,
                priority
            );

            let output = hidden_cmd("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                .output()
                .map_err(|e| format!("Error al ejecutar: {}", e))?;

            if output.status.success() {
                Ok(format!("PID {} actualizado a {}", pid, priority))
            } else {
                Err(
                    "Acceso denegado (ejecuta la app como administrador) o proceso cerrado.".to_string()
                )
            }
        }).await
        .map_err(|e| format!("Error de hilo: {}", e))?
}
