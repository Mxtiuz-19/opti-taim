use std::sync::{Mutex, OnceLock};
use sysinfo::{ProcessesToUpdate, System};
use serde::Serialize;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::process::Command;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

fn hidden_cmd(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

#[derive(Serialize)]
pub struct OverlayStats {
    pub cpu: f32,
    pub ram: f32,
    pub ping_ms: Option<u32>,
    pub fps: Option<u32>,
}

#[derive(Serialize)]
pub struct BoostResult {
    pub freed_mb: i64,
    pub eco_count: usize,
    pub message: String,
}

fn read_ping_once() -> Option<u32> {
    let mut cmd = hidden_cmd("ping");
    cmd.args(["-n", "1", "-w", "900", "1.1.1.1"]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }

    let out = cmd.output().ok()?;
    let txt = String::from_utf8_lossy(&out.stdout);
    for token in txt.split_whitespace() {
        let low = token.to_lowercase();
        if let Some(idx) = low.find("ms") {
            let before = &low[..idx];
            if let Some(val_str) = before.split(['=', '<']).last() {
                if let Ok(ms) = val_str.trim().parse::<u32>() {
                    return Some(ms);
                }
            }
        }
    }
    None
}

static HUD_SYS: OnceLock<Mutex<Option<System>>> = OnceLock::new();

fn read_cpu_ram_fast() -> (f32, f32) {
    let mutex = HUD_SYS.get_or_init(|| {
        let mut s = System::new().ok();
        if let Some(ref mut sys) = s {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
        }
        Mutex::new(s)
    });

    let Ok(mut guard) = mutex.lock() else {
        return (0.0, 0.0);
    };
    let Some(sys) = guard.as_mut() else {
        return (0.0, 0.0);
    };

    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let cpu = sys.global_cpu_usage().clamp(0.0, 100.0);
    let total = sys.total_memory() as f64;
    let used = sys.used_memory() as f64;
    let ram = if total > 0.0 {
        ((used / total) * 1000.0).round() as f32 / 10.0
    } else {
        0.0
    };

    (cpu, ram)
}

#[tauri::command]
pub async fn toggle_overlay(app: AppHandle, enabled: bool) -> Result<bool, String> {
    if enabled {
        if let Some(win) = app.get_webview_window("overlay") {
            let _ = win.show();
            crate::fps::start_fps_monitor();
            return Ok(true);
        }
        WebviewWindowBuilder::new(&app, "overlay", WebviewUrl::App("overlay.html".into()))
            .title("PC Optimizer HUD")
            .inner_size(430.0, 44.0)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .position(24.0, 24.0)
            .build()
            .map_err(|e| format!("No se pudo abrir el mini monitor: {}", e))?;

        crate::fps::start_fps_monitor();
        Ok(true)
    } else {
        if let Some(win) = app.get_webview_window("overlay") {
            let _ = win.hide();
        }
        crate::fps::stop_fps_monitor();
        Ok(false)
    }
}

#[tauri::command]
pub async fn get_fast_ping() -> Result<Option<u32>, String> {
    tauri::async_runtime::spawn_blocking(read_ping_once)
        .await
        .map_err(|e| format!("Error ping: {}", e))
}

#[tauri::command]
pub async fn get_overlay_stats() -> Result<OverlayStats, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let ping_handle = std::thread::spawn(read_ping_once);
        let (cpu, ram) = read_cpu_ram_fast();
        let ping_ms = ping_handle.join().ok().flatten();

        OverlayStats {
            cpu,
            ram,
            ping_ms,
            fps: crate::fps::get_current_fps(),
        }
    })
    .await
    .map_err(|e| format!("Error leyendo overlay: {}", e))
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit_handle: i32, process_id: u32) -> *mut core::ffi::c_void;
    fn SetPriorityClass(process: *mut core::ffi::c_void, priority_class: u32) -> i32;
    fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "psapi")]
unsafe extern "system" {
    fn EmptyWorkingSet(process: *mut core::ffi::c_void) -> i32;
}

#[tauri::command]
pub async fn quick_ram_boost() -> Result<BoostResult, String> {
    tauri::async_runtime::spawn_blocking(|| {
        const BG_NAMES: [&str; 7] = [
            "chrome.exe",
            "brave.exe",
            "msedge.exe",
            "firefox.exe",
            "opera.exe",
            "discord.exe",
            "spotify.exe",
        ];

        let mutex = HUD_SYS.get_or_init(|| {
            let mut s = System::new().ok();
            if let Some(ref mut sys) = s {
                sys.refresh_memory();
            }
            Mutex::new(s)
        });

        let (free_before, eco_count, pids_to_trim, bg_pids) = {
            let Ok(mut guard) = mutex.lock() else {
                return Err("Estado ocupado".to_string());
            };
            let Some(sys) = guard.as_mut() else {
                return Err("No se pudo inicializar sysinfo".to_string());
            };

            sys.refresh_memory();
            let before = sys.available_memory() as i64 / 1_048_576;

            sys.refresh_processes(ProcessesToUpdate::All, true);
            let mut trim_pids = Vec::new();
            let mut eco_pids = Vec::new();

            for (pid, p) in sys.processes() {
                let id = pid.as_u32();
                if id == 0 {
                    continue;
                }
                let name = p.name().to_string_lossy().to_lowercase();
                if BG_NAMES.contains(&name.as_str()) {
                    eco_pids.push(id);
                }
                trim_pids.push(id);
            }

            let count = eco_pids.len();
            (before, count, trim_pids, eco_pids)
        };

        #[cfg(target_os = "windows")]
        {
            const PROCESS_SET_INFORMATION: u32 = 0x0200;
            const PROCESS_SET_QUOTA: u32 = 0x0100;
            const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
            const IDLE_PRIORITY_CLASS: u32 = 0x00000040;

            for pid in bg_pids {
                unsafe {
                    let h = OpenProcess(
                        PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
                        0,
                        pid,
                    );
                    if !h.is_null() {
                        let _ = SetPriorityClass(h, IDLE_PRIORITY_CLASS);
                        let _ = CloseHandle(h);
                    }
                }
            }

            for pid in pids_to_trim {
                unsafe {
                    let h = OpenProcess(
                        PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION,
                        0,
                        pid,
                    );
                    if !h.is_null() {
                        let _ = EmptyWorkingSet(h);
                        let _ = CloseHandle(h);
                    }
                }
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(120));

        let free_after = mutex
            .lock()
            .ok()
            .and_then(|mut g| {
                g.as_mut().map(|s| {
                    s.refresh_memory();
                    s.available_memory() as i64 / 1_048_576
                })
            })
            .unwrap_or(free_before);

        let freed_mb = (free_after - free_before).max(0);

        Ok(BoostResult {
            freed_mb,
            eco_count,
            message: format!("+{} MB libres · {} apps en Eficiencia", freed_mb, eco_count),
        })
    })
    .await
    .map_err(|e| format!("Error en Boost: {}", e))?
}

#[tauri::command]
pub async fn apply_hud_layout(
    app: AppHandle,
    corner: String,
    vertical: bool,
    width: Option<f64>,
    height: Option<f64>,
) -> Result<(), String> {
    let Some(win) = app.get_webview_window("overlay") else {
        return Ok(());
    };

    let w = width
        .unwrap_or(if vertical { 152.0 } else { 430.0 })
        .max(72.0);
    let h = height
        .unwrap_or(if vertical { 176.0 } else { 44.0 })
        .max(30.0);
    let _ = win.set_size(tauri::LogicalSize::new(w, h));

    if let Ok(Some(monitor)) = win.current_monitor() {
        let size = monitor.size();
        let scale = monitor.scale_factor();
        let sw = (size.width as f64) / scale;
        let sh = (size.height as f64) / scale;
        let margin = 20.0;

        let (x, y) = match corner.as_str() {
            "top-right" => (sw - w - margin, margin),
            "bottom-left" => (margin, sh - h - margin - 48.0),
            "bottom-right" => (sw - w - margin, sh - h - margin - 48.0),
            _ => (margin, margin),
        };
        let _ = win.set_position(tauri::LogicalPosition::new(x, y));
    }

    Ok(())
}
