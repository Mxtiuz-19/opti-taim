use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Serialize)]
pub struct ScanReport {
    temp_files: u32,
    temp_mb: f64,
    power_plan: String,
}

#[derive(Deserialize)]
pub struct QuickFixOptions {
    clean_temp: bool,
    flush_dns: bool,
    eco_heavy_apps: bool,
    high_performance: bool,
    heavy_pids: Vec<u32>,
    #[serde(default)]
    excluded_games: Vec<String>,
}

#[derive(Serialize)]
pub struct QuickFixResult {
    messages: Vec<String>,
}

#[derive(Serialize)]
pub struct DeepScanReport {
    user_temp_mb: f64,
    win_temp_mb: f64,
    prefetch_mb: f64,
    win_update_mb: f64,
    win_logs_mb: f64,
    total_mb: f64,
}

#[derive(Deserialize)]
pub struct DeepCleanOptions {
    user_temp: bool,
    win_temp: bool,
    prefetch: bool,
    win_update: bool,
    win_logs: bool,
}

#[derive(Serialize)]
pub struct ExtraScanResult {
    pub shaders_mb: f64,
    pub thumbnails_mb: f64,
    pub recycle_mb: f64,
}

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

fn dir_stats(path: &Path) -> (u32, u64) {
    let mut count = 0u32;
    let mut bytes = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let (c, b) = dir_stats(&p);
            count += c;
            bytes += b;
        } else if let Ok(meta) = p.metadata() {
            count += 1;
            bytes += meta.len();
        }
    }
    (count, bytes)
}

fn remove_dir_contents(path: &Path) -> u64 {
    let mut freed = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let (_, b) = dir_stats(&p);
            if fs::remove_dir_all(&p).is_ok() {
                freed += b;
            }
        } else if let Ok(meta) = p.metadata() {
            if fs::remove_file(&p).is_ok() {
                freed += meta.len();
            }
        }
    }
    freed
}

fn safe_log_dirs() -> Vec<PathBuf> {
    vec![
        PathBuf::from(r"C:\Windows\Logs\CBS"),
        PathBuf::from(r"C:\Windows\Logs\MoSetup"),
        PathBuf::from(r"C:\Windows\Panther"),
    ]
}

fn get_active_power_plan() -> String {
    if let Ok(out) = hidden_cmd("powercfg").args(["/getactivescheme"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        if let (Some(start), Some(end)) = (text.find('('), text.rfind(')')) {
            if end > start {
                return text[start + 1..end].to_string();
            }
        }
    }
    "Equilibrado".to_string()
}

fn close_process(image_name: &str) {
    let _ = hidden_cmd("taskkill")
        .args(["/F", "/IM", image_name])
        .output();
}

#[tauri::command]
pub async fn scan_system() -> Result<ScanReport, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let temp_dir = env::temp_dir();
        let (temp_files, temp_bytes) = dir_stats(&temp_dir);
        ScanReport {
            temp_files,
            temp_mb: temp_bytes as f64 / 1_048_576.0,
            power_plan: get_active_power_plan(),
        }
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))
}

#[tauri::command]
pub async fn run_quick_fix(options: QuickFixOptions) -> Result<QuickFixResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut messages = Vec::new();

        if options.clean_temp {
            let freed = remove_dir_contents(&env::temp_dir());
            messages.push(format!(
                "Temporales: {:.1} MB liberados.",
                freed as f64 / 1_048_576.0
            ));
        }

        if options.flush_dns {
            match hidden_cmd("ipconfig").args(["/flushdns"]).output() {
                Ok(out) if out.status.success() => {
                    messages.push("Caché DNS vaciada correctamente.".to_string());
                }
                _ => messages.push("No se pudo vaciar la caché DNS.".to_string()),
            }
        }

        if options.eco_heavy_apps {
            use std::collections::HashSet;
            use sysinfo::{Pid, ProcessesToUpdate, System};

            let mut excluded: HashSet<String> = crate::game_boost::KNOWN_GAMES
                .iter()
                .map(|(exe, _)| exe.to_lowercase())
                .collect();
            for item in &options.excluded_games {
                let norm = item.trim().to_lowercase();
                if !norm.is_empty() {
                    excluded.insert(norm.clone());
                    if let Some(base) = norm.strip_suffix(".exe") {
                        excluded.insert(base.to_string());
                    }
                }
            }

            let mut sys = System::new().ok();
            if let Some(s) = sys.as_mut() {
                s.refresh_processes(ProcessesToUpdate::All, true);
            }

            let mut changed = 0u32;
            let mut skipped_games = 0u32;

            for pid in options.heavy_pids {
                if let Some(proc_info) = sys.as_ref().and_then(|s| s.process(Pid::from_u32(pid))) {
                    let pname = proc_info.name().to_string_lossy().to_lowercase();
                    let pbase = pname.strip_suffix(".exe").unwrap_or(&pname);
                    if excluded.contains(&pname) || excluded.contains(pbase) {
                        skipped_games += 1;
                        continue;
                    }
                }

                let script = format!(
                    "$p = Get-Process -Id {} -ErrorAction Stop; $p.PriorityClass = 'Idle'",
                    pid
                );
                if let Ok(out) = hidden_cmd("powershell")
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                    .output()
                {
                    if out.status.success() {
                        changed += 1;
                    }
                }
            }

            if skipped_games > 0 {
                messages.push(format!(
                    "Eficiencia aplicada a {} procesos pesados ({} juegos/protegidos omitidos).",
                    changed, skipped_games
                ));
            } else {
                messages.push(format!(
                    "Eficiencia aplicada a {} procesos pesados.",
                    changed
                ));
            }
        }

        if options.high_performance {
            match hidden_cmd("powercfg")
                .args(["/setactive", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"])
                .output()
            {
                Ok(out) if out.status.success() => {
                    messages.push("Plan de energía cambiado a Alto rendimiento.".to_string());
                }
                _ => messages.push("No se pudo cambiar el plan de energía.".to_string()),
            }
        }

        if messages.is_empty() {
            messages.push("No seleccionaste ninguna opción.".to_string());
        }

        QuickFixResult { messages }
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))
}

#[tauri::command]
pub async fn scan_deep_cleanup() -> Result<DeepScanReport, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mb = |b: u64| b as f64 / 1_048_576.0;

        let user_temp_b = dir_stats(&env::temp_dir()).1;
        let win_temp_b = dir_stats(Path::new(r"C:\Windows\Temp")).1;
        let prefetch_b = dir_stats(Path::new(r"C:\Windows\Prefetch")).1;
        let win_update_b = dir_stats(Path::new(r"C:\Windows\SoftwareDistribution\Download")).1;
        let win_logs_b: u64 = safe_log_dirs().iter().map(|d| dir_stats(d).1).sum();

        let total_b = user_temp_b + win_temp_b + prefetch_b + win_update_b + win_logs_b;

        DeepScanReport {
            user_temp_mb: mb(user_temp_b),
            win_temp_mb: mb(win_temp_b),
            prefetch_mb: mb(prefetch_b),
            win_update_mb: mb(win_update_b),
            win_logs_mb: mb(win_logs_b),
            total_mb: mb(total_b),
        }
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))
}

#[tauri::command]
pub async fn run_deep_cleanup(options: DeepCleanOptions) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut freed = 0u64;
        let mut count = 0u32;

        if options.user_temp {
            freed += remove_dir_contents(&env::temp_dir());
            count += 1;
        }
        if options.win_temp {
            freed += remove_dir_contents(Path::new(r"C:\Windows\Temp"));
            count += 1;
        }
        if options.prefetch {
            freed += remove_dir_contents(Path::new(r"C:\Windows\Prefetch"));
            count += 1;
        }
        if options.win_update {
            freed += remove_dir_contents(Path::new(r"C:\Windows\SoftwareDistribution\Download"));
            count += 1;
        }
        if options.win_logs {
            for dir in safe_log_dirs() {
                freed += remove_dir_contents(&dir);
            }
            count += 1;
        }

        if count == 0 {
            return Err("Selecciona al menos una categoría para limpiar.".to_string());
        }

        Ok(format!(
            "Limpieza completada en {} categorías: {:.1} MB liberados.",
            count,
            freed as f64 / 1_048_576.0
        ))
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn clean_browser_cache(browsers: Vec<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if browsers.is_empty() {
            return Err("Selecciona al menos un navegador.".to_string());
        }

        let local = env::var("LOCALAPPDATA").unwrap_or_default();
        if local.is_empty() {
            return Err("No se pudo localizar LOCALAPPDATA.".to_string());
        }

        let mut total_bytes = 0u64;
        let mut cleaned = Vec::new();

        for b in browsers {
            match b.as_str() {
                "chrome" => {
                    close_process("chrome.exe");
                    let base = Path::new(&local).join(r"Google\Chrome\User Data");
                    for sub in ["Default", "Profile 1", "Profile 2"] {
                        for folder in ["Cache", r"Code Cache", "GPUCache"] {
                            total_bytes += remove_dir_contents(&base.join(sub).join(folder));
                        }
                    }
                    cleaned.push("Chrome");
                }
                "brave" => {
                    close_process("brave.exe");
                    let base = Path::new(&local).join(r"BraveSoftware\Brave-Browser\User Data");
                    for sub in ["Default", "Profile 1", "Profile 2"] {
                        for folder in ["Cache", r"Code Cache", "GPUCache"] {
                            total_bytes += remove_dir_contents(&base.join(sub).join(folder));
                        }
                    }
                    cleaned.push("Brave");
                }
                "edge" => {
                    close_process("msedge.exe");
                    let base = Path::new(&local).join(r"Microsoft\Edge\User Data");
                    for sub in ["Default", "Profile 1", "Profile 2"] {
                        for folder in ["Cache", r"Code Cache", "GPUCache"] {
                            total_bytes += remove_dir_contents(&base.join(sub).join(folder));
                        }
                    }
                    cleaned.push("Edge");
                }
                "firefox" => {
                    close_process("firefox.exe");
                    let profiles = Path::new(&local).join(r"Mozilla\Firefox\Profiles");
                    if let Ok(entries) = fs::read_dir(profiles) {
                        for entry in entries.flatten() {
                            total_bytes += remove_dir_contents(&entry.path().join("cache2"));
                            total_bytes += remove_dir_contents(&entry.path().join("startupCache"));
                        }
                    }
                    cleaned.push("Firefox");
                }
                _ => {}
            }
        }

        Ok(format!(
            "Caché limpiada en {} ({:.1} MB liberados). Tus contraseñas e historial no se tocaron.",
            cleaned.join(", "),
            total_bytes as f64 / 1_048_576.0
        ))
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

fn shader_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(local) = env::var("LOCALAPPDATA") {
        let base = Path::new(&local);
        dirs.push(base.join("D3DSCache"));
        dirs.push(base.join("NVIDIA").join("DXCache"));
        dirs.push(base.join("NVIDIA").join("GLCache"));
        dirs.push(base.join("AMD").join("DxCache"));
    }
    dirs
}

fn thumbnails_dir() -> Option<PathBuf> {
    env::var("LOCALAPPDATA").ok().map(|l| {
        Path::new(&l)
            .join("Microsoft")
            .join("Windows")
            .join("Explorer")
    })
}

fn recycle_bin_bytes() -> u64 {
    let script = r#"
        $shell = New-Object -ComObject Shell.Application
        $bin = $shell.Namespace(0xA)
        $sum = 0
        foreach ($item in $bin.Items()) { $sum += $item.Size }
        $sum
    "#;
    let out = hidden_cmd("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
        .output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout);
        return s.trim().parse::<u64>().unwrap_or(0);
    }
    0
}

#[tauri::command]
pub async fn scan_extra_cleanup() -> Result<ExtraScanResult, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let shaders_bytes: u64 = shader_dirs().iter().map(|d| dir_stats(d).1).sum();

        let mut thumb_bytes = 0u64;
        if let Some(dir) = thumbnails_dir() {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                        if name.starts_with("thumbcache_") {
                            if let Ok(meta) = p.metadata() {
                                thumb_bytes += meta.len();
                            }
                        }
                    }
                }
            }
        }

        let recycle_bytes = recycle_bin_bytes();
        let to_mb = |b: u64| ((b as f64) / 1024.0 / 1024.0 * 10.0).round() / 10.0;

        Ok(ExtraScanResult {
            shaders_mb: to_mb(shaders_bytes),
            thumbnails_mb: to_mb(thumb_bytes),
            recycle_mb: to_mb(recycle_bytes),
        })
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn run_extra_cleanup(
    shaders: bool,
    thumbnails: bool,
    recycle: bool,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut freed_bytes = 0u64;

        if shaders {
            for dir in shader_dirs() {
                freed_bytes += remove_dir_contents(&dir);
            }
        }

        if thumbnails {
            if let Some(dir) = thumbnails_dir() {
                if let Ok(entries) = fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                            if name.starts_with("thumbcache_") {
                                if let Ok(meta) = p.metadata() {
                                    let sz = meta.len();
                                    if fs::remove_file(&p).is_ok() {
                                        freed_bytes += sz;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if recycle {
            let before = recycle_bin_bytes();
            let _ = hidden_cmd("powershell")
                .args([
                    "-NoProfile",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    "Clear-RecycleBin -Force -ErrorAction SilentlyContinue",
                ])
                .output();
            freed_bytes += before;
        }

        let mb = ((freed_bytes as f64) / 1024.0 / 1024.0 * 10.0).round() / 10.0;
        Ok(format!("Limpieza extra completada (~{} MB liberados).", mb))
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}
