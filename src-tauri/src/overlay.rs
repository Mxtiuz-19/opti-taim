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

fn read_cpu_ram_fast() -> (f32, f32) {
    let script = r#"
$cpu = (Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average
$os = Get-CimInstance Win32_OperatingSystem
$ram = [math]::Round((($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / $os.TotalVisibleMemorySize) * 100, 1)
Write-Output "$cpu|$ram"
"#;
    let Ok(out) = hidden_cmd("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
        .output()
    else {
        return (0.0, 0.0);
    };
    let txt = String::from_utf8_lossy(&out.stdout);
    let mut parts = txt.trim().split('|');
    let cpu = parts
        .next()
        .and_then(|s| s.trim().replace(',', ".").parse::<f32>().ok())
        .unwrap_or(0.0);
    let ram = parts
        .next()
        .and_then(|s| s.trim().replace(',', ".").parse::<f32>().ok())
        .unwrap_or(0.0);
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

#[tauri::command]
pub async fn quick_ram_boost() -> Result<BoostResult, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class MemTrim {
    [DllImport("psapi.dll")]
    public static extern bool EmptyWorkingSet(IntPtr hProcess);
}
"@
$osBefore = Get-CimInstance Win32_OperatingSystem
$freeBefore = [math]::Round($osBefore.FreePhysicalMemory / 1024)

$bgNames = @('chrome','brave','msedge','firefox','opera','discord','spotify')
$ecoCount = 0
foreach ($p in Get-Process) {
    if ($bgNames -contains $p.Name.ToLower()) {
        try {
            $p.PriorityClass = 'Idle'
            $ecoCount++
        } catch {}
    }
    try {
        [void][MemTrim]::EmptyWorkingSet($p.Handle)
    } catch {}
}

Start-Sleep -Milliseconds 150
$osAfter = Get-CimInstance Win32_OperatingSystem
$freeAfter = [math]::Round($osAfter.FreePhysicalMemory / 1024)
$freed = [math]::Max(0, $freeAfter - $freeBefore)
Write-Output "$freed|$ecoCount"
"#;

        let out = hidden_cmd("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
            .output()
            .map_err(|e| format!("Error optimizando RAM: {}", e))?;

        let txt = String::from_utf8_lossy(&out.stdout);
        let mut parts = txt.trim().split('|');
        let freed_mb = parts
            .next()
            .and_then(|s| s.trim().parse::<i64>().ok())
            .unwrap_or(0);
        let eco_count = parts
            .next()
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0);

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
