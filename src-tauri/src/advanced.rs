use serde::Serialize;
use std::sync::{Mutex, OnceLock};
use sysinfo::{ProcessesToUpdate, System};

#[derive(Serialize)]
pub struct FpsCheckItem {
    pub label: String,
    pub value: String,
    pub status: String, // "ok" | "warn" | "info"
    pub tip: String,
}

fn read_trim_enabled() -> Option<bool> {
    let out = hidden_cmd("fsutil")
        .args(["behavior", "query", "DisableDeleteNotify"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let txt = String::from_utf8_lossy(&out.stdout);
    // DisableDeleteNotify = 0 significa TRIM habilitado
    for line in txt.lines() {
        if line.contains('=') {
            let val = line.split('=').last()?.trim();
            if val.starts_with('0') {
                return Some(true);
            }
            if val.starts_with('1') {
                return Some(false);
            }
        }
    }
    None
}

fn read_active_plan_label() -> String {
    let Ok(out) = hidden_cmd("powercfg").args(["/getactivescheme"]).output() else {
        return "Desconocido".to_string();
    };
    let txt = String::from_utf8_lossy(&out.stdout).to_lowercase();
    if txt.contains("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c") || txt.contains("alto rendimiento") || txt.contains("high performance") {
        "Alto rendimiento".to_string()
    } else if txt.contains("e9a42b02-d5df-448d-aa00-03f14749eb61") || txt.contains("máximo") || txt.contains("ultimate") || txt.contains("extremo") {
        "Rendimiento extremo".to_string()
    } else if txt.contains("381b4222-f694-41f0-9685-ff5bb260df2e") || txt.contains("equilibrado") || txt.contains("balanced") {
        "Equilibrado".to_string()
    } else {
        "Personalizado".to_string()
    }
}

#[tauri::command]
pub async fn get_fps_diagnostics() -> Result<Vec<FpsCheckItem>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut items = Vec::new();

        // 1. VBS / Integridad de memoria (HVCI)
        let hvci_on = read_reg_dword_adv(
            r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            "Enabled",
        )
        .map(|v| v == 1)
        .unwrap_or(false);
        items.push(FpsCheckItem {
            label: "Integridad de memoria (HVCI)".to_string(),
            value: if hvci_on { "Activa".to_string() } else { "Inactiva".to_string() },
            status: if hvci_on { "warn".to_string() } else { "ok".to_string() },
            tip: if hvci_on {
                "Protege el sistema pero puede restar FPS en algunos juegos. Puedes revisarla en Seguridad de Windows.".to_string()
            } else {
                "Sin sobrecarga de virtualización en juegos.".to_string()
            },
        });

        // 2. TRIM en SSD
        match read_trim_enabled() {
            Some(true) => items.push(FpsCheckItem {
                label: "TRIM en disco (SSD)".to_string(),
                value: "Activo".to_string(),
                status: "ok".to_string(),
                tip: "Windows mantiene limpio el rendimiento del SSD.".to_string(),
            }),
            Some(false) => items.push(FpsCheckItem {
                label: "TRIM en disco (SSD)".to_string(),
                value: "Desactivado".to_string(),
                status: "warn".to_string(),
                tip: "Si usas SSD, activar TRIM ayuda a mantener tiempos de carga rápidos.".to_string(),
            }),
            None => items.push(FpsCheckItem {
                label: "TRIM en disco (SSD)".to_string(),
                value: "No detectado".to_string(),
                status: "info".to_string(),
                tip: "Ejecuta como administrador para consultar este estado.".to_string(),
            }),
        }

        // 3. Plan de energía
        let plan = read_active_plan_label();
        let plan_ok = plan == "Alto rendimiento" || plan == "Rendimiento extremo";
        items.push(FpsCheckItem {
            label: "Plan de energía".to_string(),
            value: plan,
            status: if plan_ok { "ok".to_string() } else { "info".to_string() },
            tip: if plan_ok {
                "Configurado para máxima respuesta.".to_string()
            } else {
                "Ideal para uso diario; usa Alto rendimiento si juegas competitivo.".to_string()
            },
        });

        // 4. HAGS
        let hags_on = read_reg_dword_adv(
            r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "HwSchMode",
        )
        .map(|v| v == 2)
        .unwrap_or(false);
        items.push(FpsCheckItem {
            label: "HAGS (GPU por hardware)".to_string(),
            value: if hags_on { "Activo".to_string() } else { "Inactivo".to_string() },
            status: if hags_on { "ok".to_string() } else { "info".to_string() },
            tip: "Puedes cambiarlo desde Rendimiento → Fluidez y Tirones.".to_string(),
        });

        // 5. MPO
        let mpo_off = read_reg_dword_adv(
            r"HKLM\SOFTWARE\Microsoft\Windows\Dwm",
            "OverlayTestMode",
        )
        .map(|v| v == 5)
        .unwrap_or(false);
        items.push(FpsCheckItem {
            label: "MPO (Multiplane Overlay)".to_string(),
            value: if mpo_off { "Desactivado".to_string() } else { "Por defecto".to_string() },
            status: "info".to_string(),
            tip: if mpo_off {
                "Evita parpadeos o tirones con Discord/navegadores abiertos.".to_string()
            } else {
                "Normal de Windows; desactívalo solo si notas tirones en juegos.".to_string()
            },
        });

        // 6. Espacio libre en disco principal
        if let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() {
            if let Some(d) = disks.first() {
                let total_gb = d.total_space() as f64 / 1_073_741_824.0;
                let free_gb = d.available_space() as f64 / 1_073_741_824.0;
                let low = free_gb < 20.0 || (total_gb > 0.0 && (free_gb / total_gb) < 0.15);
                items.push(FpsCheckItem {
                    label: "Espacio libre en disco".to_string(),
                    value: format!("{free_gb:.0} GB / {total_gb:.0} GB"),
                    status: if low { "warn".to_string() } else { "ok".to_string() },
                    tip: if low {
                        "Espacio bajo: usa la pestaña Limpieza para recuperar fluidez.".to_string()
                    } else {
                        "Buen margen libre para caché, actualizaciones y juegos.".to_string()
                    },
                });
            }
        }

        Ok(items)
    })
    .await
    .map_err(|e| format!("Error ejecutando diagnóstico: {e}"))?
}

#[tauri::command]
pub fn open_core_isolation_settings() -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/c", "start", "windowsdefender://coreisolation"])
        .spawn()
        .map_err(|e| format!("No se pudo abrir Seguridad de Windows: {e}"))?;
    Ok(())
}

#[derive(Serialize)]
pub struct MemoryBreakdown {
    pub total_mb: u64,
    pub used_mb: u64,
    pub available_mb: u64,
    pub standby_mb: u64,
    pub used_percent: f32,
}

#[derive(Serialize)]
pub struct StandbyPurgeResult {
    pub freed_mb: i64,
    pub standby_purged: bool,
    pub message: String,
}

static ADV_SYS: OnceLock<Mutex<Option<System>>> = OnceLock::new();

fn read_memory_snapshot() -> Result<MemoryBreakdown, String> {
    let mutex = ADV_SYS.get_or_init(|| Mutex::new(System::new().ok()));
    let mut guard = mutex.lock().map_err(|_| "Estado ocupado".to_string())?;
    let sys = guard.as_mut().ok_or_else(|| "No se pudo iniciar sysinfo".to_string())?;

    sys.refresh_memory();
    let total_mb = sys.total_memory() / 1_048_576;
    let used_mb = sys.used_memory() / 1_048_576;
    let available_mb = sys.available_memory() / 1_048_576;
    let free_mb = sys.free_memory() / 1_048_576;
    let standby_mb = available_mb.saturating_sub(free_mb);
    let used_percent = if total_mb > 0 {
        ((used_mb as f64 / total_mb as f64) * 100.0) as f32
    } else {
        0.0
    };

    Ok(MemoryBreakdown {
        total_mb,
        used_mb,
        available_mb,
        standby_mb,
        used_percent,
    })
}

#[tauri::command]
pub async fn get_memory_breakdown() -> Result<MemoryBreakdown, String> {
    tauri::async_runtime::spawn_blocking(read_memory_snapshot)
        .await
        .map_err(|e| format!("Error leyendo RAM: {e}"))?
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct Luid {
    low_part: u32,
    high_part: i32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct LuidAndAttributes {
    luid: Luid,
    attributes: u32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct TokenPrivileges {
    privilege_count: u32,
    privileges: [LuidAndAttributes; 1],
}

#[cfg(target_os = "windows")]
#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(
        process_handle: *mut core::ffi::c_void,
        desired_access: u32,
        token_handle: *mut *mut core::ffi::c_void,
    ) -> i32;
    fn LookupPrivilegeValueW(
        system_name: *const u16,
        name: *const u16,
        luid: *mut Luid,
    ) -> i32;
    fn AdjustTokenPrivileges(
        token_handle: *mut core::ffi::c_void,
        disable_all: i32,
        new_state: *const TokenPrivileges,
        buffer_length: u32,
        previous_state: *mut core::ffi::c_void,
        return_length: *mut u32,
    ) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtSetSystemInformation(
        system_information_class: i32,
        system_information: *mut core::ffi::c_void,
        system_information_length: u32,
    ) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "psapi")]
unsafe extern "system" {
    fn EmptyWorkingSet(process: *mut core::ffi::c_void) -> i32;
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut core::ffi::c_void;
    fn OpenProcess(access: u32, inherit_handle: i32, process_id: u32) -> *mut core::ffi::c_void;
    fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
}

#[cfg(target_os = "windows")]
fn try_purge_standby_nt() -> bool {
    const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
    const TOKEN_QUERY: u32 = 0x0008;
    const SE_PRIVILEGE_ENABLED: u32 = 0x00000002;
    const SYSTEM_MEMORY_LIST_INFORMATION: i32 = 80;
    let mut cmd_purge_standby: u32 = 4; // MemoryPurgeStandbyList

    let priv_name: Vec<u16> = "SeProfileSingleProcessPrivilege\0".encode_utf16().collect();

    unsafe {
        let mut token: *mut core::ffi::c_void = core::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return false;
        }

        let mut luid = Luid { low_part: 0, high_part: 0 };
        let ok_lookup = LookupPrivilegeValueW(core::ptr::null(), priv_name.as_ptr(), &mut luid) != 0;
        if ok_lookup {
            let tp = TokenPrivileges {
                privilege_count: 1,
                privileges: [LuidAndAttributes {
                    luid,
                    attributes: SE_PRIVILEGE_ENABLED,
                }],
            };
            let _ = AdjustTokenPrivileges(
                token,
                0,
                &tp,
                core::mem::size_of::<TokenPrivileges>() as u32,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
        }
        let _ = CloseHandle(token);

        if !ok_lookup {
            return false;
        }

        let status = NtSetSystemInformation(
            SYSTEM_MEMORY_LIST_INFORMATION,
            (&mut cmd_purge_standby as *mut u32).cast(),
            core::mem::size_of::<u32>() as u32,
        );
        status == 0
    }
}

#[tauri::command]
pub async fn purge_standby_list() -> Result<StandbyPurgeResult, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let before = read_memory_snapshot()?;

        // Recortar working sets de procesos
        let pids: Vec<u32> = {
            let mutex = ADV_SYS.get_or_init(|| Mutex::new(System::new().ok()));
            let Ok(mut guard) = mutex.lock() else {
                return Err("Estado ocupado".to_string());
            };
            let Some(sys) = guard.as_mut() else {
                return Err("No se pudo iniciar sysinfo".to_string());
            };
            sys.refresh_processes(ProcessesToUpdate::All, true);
            sys.processes().keys().map(|p| p.as_u32()).filter(|&id| id > 0).collect()
        };

        #[cfg(target_os = "windows")]
        let standby_purged = {
            const PROCESS_SET_QUOTA: u32 = 0x0100;
            const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
            for pid in pids {
                unsafe {
                    let h = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                    if !h.is_null() {
                        let _ = EmptyWorkingSet(h);
                        let _ = CloseHandle(h);
                    }
                }
            }
            try_purge_standby_nt()
        };

        #[cfg(not(target_os = "windows"))]
        let standby_purged = {
            let _ = pids;
            false
        };

        std::thread::sleep(std::time::Duration::from_millis(120));
        let after = read_memory_snapshot()?;
        let freed_mb = (after.available_mb as i64 - before.available_mb as i64).max(0);

        let message = if standby_purged {
            format!("Standby List vaciada · +{} MB disponibles", freed_mb)
        } else {
            format!(
                "RAM recortada (+{} MB). Ejecuta como administrador para vaciar la Standby List.",
                freed_mb
            )
        };

        Ok(StandbyPurgeResult {
            freed_mb,
            standby_purged,
            message,
        })
    })
    .await
    .map_err(|e| format!("Error liberando RAM: {e}"))?
}

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

fn hidden_cmd(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

#[derive(Serialize)]
pub struct CpuTuningState {
    pub priority_separation: u32,
    pub core_parking_off: bool,
    pub min_cpu_pct: u32,
}

fn read_reg_dword_adv(key: &str, value_name: &str) -> Option<u32> {
    let out = hidden_cmd("reg").args(["query", key, "/v", value_name]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let txt = String::from_utf8_lossy(&out.stdout);
    for line in txt.lines() {
        if line.contains("REG_DWORD") {
            let last = line.split_whitespace().last()?;
            if let Some(hex) = last.strip_prefix("0x").or_else(|| last.strip_prefix("0X")) {
                return u32::from_str_radix(hex, 16).ok();
            }
            return last.parse::<u32>().ok();
        }
    }
    None
}

fn read_power_ac_value(subgroup: &str, setting: &str) -> Option<u32> {
    let out = hidden_cmd("powercfg")
        .args(["/q", "SCHEME_CURRENT", subgroup, setting])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let txt = String::from_utf8_lossy(&out.stdout);
    for line in txt.lines() {
        let low = line.to_lowercase();
        if low.contains("corriente alterna") || low.contains("current ac power setting index") {
            let last = line.split(':').last()?.trim();
            if let Some(hex) = last.strip_prefix("0x").or_else(|| last.strip_prefix("0X")) {
                return u32::from_str_radix(hex, 16).ok();
            }
            return last.parse::<u32>().ok();
        }
    }
    None
}

#[tauri::command]
pub async fn get_cpu_tuning_state() -> Result<CpuTuningState, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let priority_separation = read_reg_dword_adv(
            r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl",
            "Win32PrioritySeparation",
        )
        .unwrap_or(2);

        let core_min = read_power_ac_value("SUB_PROCESSOR", "CPMINCORES").unwrap_or(100);
        let min_cpu_pct = read_power_ac_value("SUB_PROCESSOR", "PROCTHROTTLEMIN").unwrap_or(5);

        Ok(CpuTuningState {
            priority_separation,
            core_parking_off: core_min >= 100,
            min_cpu_pct,
        })
    })
    .await
    .map_err(|e| format!("Error leyendo CPU: {e}"))?
}

#[tauri::command]
pub async fn apply_cpu_tuning(
    priority_separation: u32,
    disable_core_parking: bool,
    stable_cpu_clock: bool,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // 1. Win32PrioritySeparation (solo valores seguros: 2, 24, 38)
        let safe_prio = match priority_separation {
            2 | 24 | 38 => priority_separation,
            _ => 2,
        };
        let prio_str = safe_prio.to_string();
        let out = hidden_cmd("reg")
            .args([
                "add",
                r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl",
                "/v",
                "Win32PrioritySeparation",
                "/t",
                "REG_DWORD",
                "/d",
                &prio_str,
                "/f",
            ])
            .output()
            .map_err(|e| format!("Error ejecutando reg: {e}"))?;
        if !out.status.success() {
            return Err("Acceso denegado. Ejecuta Opti Taim como administrador.".to_string());
        }

        // 2. Core Parking (AC)
        let min_cores = if disable_core_parking { "100" } else { "5" };
        let _ = hidden_cmd("powercfg")
            .args(["-setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "CPMINCORES", min_cores])
            .output();

        // 3. Estado mínimo/máximo del CPU (AC)
        let min_pct = if stable_cpu_clock { "100" } else { "5" };
        let _ = hidden_cmd("powercfg")
            .args(["-setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMIN", min_pct])
            .output();
        let _ = hidden_cmd("powercfg")
            .args(["-setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", "100"])
            .output();
        let _ = hidden_cmd("powercfg").args(["-setactive", "SCHEME_CURRENT"]).output();

        Ok(format!(
            "CPU actualizado · Prioridad={safe_prio} · Core Parking={} · Mín={min_pct}%.",
            if disable_core_parking { "Off" } else { "Auto" }
        ))
    })
    .await
    .map_err(|e| format!("Error aplicando CPU: {e}"))?
}

#[tauri::command]
pub async fn restore_cpu_tuning() -> Result<String, String> {
    apply_cpu_tuning(2, false, false).await
}

#[tauri::command]
pub async fn get_fast_startup_enabled() -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let enabled = read_reg_dword_adv(
            r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power",
            "HiberbootEnabled",
        )
        .map(|v| v == 1)
        .unwrap_or(false);
        Ok(enabled)
    })
    .await
    .map_err(|e| format!("Error leyendo Inicio rápido: {e}"))?
}

#[tauri::command]
pub async fn set_fast_startup_enabled(enabled: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let val = if enabled { "1" } else { "0" };
        let out = hidden_cmd("reg")
            .args([
                "add",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power",
                "/v",
                "HiberbootEnabled",
                "/t",
                "REG_DWORD",
                "/d",
                val,
                "/f",
            ])
            .output()
            .map_err(|e| format!("Error ejecutando reg: {e}"))?;

        if !out.status.success() {
            return Err("Acceso denegado. Ejecuta Opti Taim como administrador.".to_string());
        }

        Ok(if enabled {
            "Inicio rápido activado.".to_string()
        } else {
            "Inicio rápido desactivado (reinicios limpios y compatible con doble arranque).".to_string()
        })
    })
    .await
    .map_err(|e| format!("Error cambiando Inicio rápido: {e}"))?
}

#[tauri::command]
pub fn run_windows_repair(tool: String) -> Result<String, String> {
    let command = match tool.as_str() {
        "sfc" => "sfc /scannow",
        "dism" => "DISM /Online /Cleanup-Image /RestoreHealth",
        _ => return Err("Herramienta no válida.".to_string()),
    };

    // Ventana visible intencional para ver el progreso real sin congelar la app
    std::process::Command::new("cmd")
        .args(["/c", "start", "cmd", "/k", command])
        .spawn()
        .map_err(|e| format!("No se pudo abrir la consola: {e}"))?;

    Ok(format!("Se abrió la consola ejecutando: {command}"))
}

#[derive(Serialize)]
pub struct TimerResolutionState {
    pub active: bool,
    pub current_ms: f64,
    pub min_ms: f64,
    pub max_ms: f64,
}

static TIMER_REQUESTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(target_os = "windows")]
#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQueryTimerResolution(min_res: *mut u32, max_res: *mut u32, current_res: *mut u32) -> i32;
    fn NtSetTimerResolution(desired_res: u32, set_res: u8, current_res: *mut u32) -> i32;
}

fn read_timer_state() -> TimerResolutionState {
    #[cfg(target_os = "windows")]
    {
        let (mut min_r, mut max_r, mut cur_r) = (0u32, 0u32, 0u32);
        unsafe {
            let _ = NtQueryTimerResolution(&mut min_r, &mut max_r, &mut cur_r);
        }
        return TimerResolutionState {
            active: TIMER_REQUESTED.load(std::sync::atomic::Ordering::Relaxed),
            current_ms: (cur_r as f64) / 10_000.0,
            min_ms: (min_r as f64) / 10_000.0,
            max_ms: (max_r as f64) / 10_000.0,
        };
    }
    #[cfg(not(target_os = "windows"))]
    TimerResolutionState {
        active: false,
        current_ms: 0.0,
        min_ms: 0.0,
        max_ms: 0.0,
    }
}

#[tauri::command]
pub fn get_timer_resolution_state() -> TimerResolutionState {
    read_timer_state()
}

#[tauri::command]
pub fn set_timer_resolution(enable: bool, target_ms: f64) -> Result<TimerResolutionState, String> {
    #[cfg(target_os = "windows")]
    {
        let clamped_ms = target_ms.clamp(0.5, 15.6);
        let desired_100ns = (clamped_ms * 10_000.0).round() as u32;
        let mut cur_r = 0u32;

        let status = unsafe { NtSetTimerResolution(desired_100ns, if enable { 1 } else { 0 }, &mut cur_r) };
        if status != 0 {
            return Err("No se pudo ajustar el temporizador de Windows.".to_string());
        }
        TIMER_REQUESTED.store(enable, std::sync::atomic::Ordering::Relaxed);
        Ok(read_timer_state())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (enable, target_ms);
        Err("Solo disponible en Windows.".to_string())
    }
}

#[derive(Serialize)]
pub struct NetworkStabilityReport {
    pub target: String,
    pub sent: usize,
    pub received: usize,
    pub loss_pct: f32,
    pub min_ms: Option<u32>,
    pub avg_ms: Option<f32>,
    pub max_ms: Option<u32>,
    pub jitter_ms: Option<f32>,
    pub verdict: String,
    pub status: String, // "ok" | "warn"
}

fn parse_ping_samples_ms(stdout: &str) -> Vec<u32> {
    let mut samples = Vec::new();
    for line in stdout.lines() {
        let low = line.to_lowercase();
        // Solo líneas de respuesta real (ignora el resumen final en inglés/español)
        if !low.contains("ttl=") && !low.contains("tiempo=") && !low.contains("time=") && !low.contains("tiempo<") && !low.contains("time<") {
            continue;
        }
        for token in low.split_whitespace() {
            if let Some(idx) = token.find("ms") {
                let before = &token[..idx];
                if let Some(val_str) = before.split(['=', '<']).last() {
                    if let Ok(ms) = val_str.trim().parse::<u32>() {
                        samples.push(ms);
                        break;
                    }
                }
            }
        }
    }
    samples
}

#[tauri::command]
pub async fn test_network_stability(target: Option<String>) -> Result<NetworkStabilityReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let host = target
            .map(|s| s.trim().to_string())
            .filter(|s| matches!(s.as_str(), "1.1.1.1" | "8.8.8.8" | "9.9.9.9"))
            .unwrap_or_else(|| "1.1.1.1".to_string());
        let sent: usize = 10;

        let out = hidden_cmd("ping")
            .args(["-n", "10", "-w", "1000", &host])
            .output()
            .map_err(|e| format!("No se pudo ejecutar ping: {e}"))?;

        let stdout = String::from_utf8_lossy(&out.stdout);
        let samples = parse_ping_samples_ms(&stdout);
        let received = samples.len().min(sent);
        let loss_pct = ((sent.saturating_sub(received)) as f32 / sent as f32) * 100.0;

        if samples.is_empty() {
            return Ok(NetworkStabilityReport {
                target: host,
                sent,
                received: 0,
                loss_pct: 100.0,
                min_ms: None,
                avg_ms: None,
                max_ms: None,
                jitter_ms: None,
                verdict: "Sin respuesta. Revisa tu conexión a internet o firewall.".to_string(),
                status: "warn".to_string(),
            });
        }

        let min_ms = *samples.iter().min().unwrap();
        let max_ms = *samples.iter().max().unwrap();
        let avg_ms = samples.iter().map(|&v| v as f32).sum::<f32>() / samples.len() as f32;
        let jitter_ms = if samples.len() >= 2 {
            let diffs: f32 = samples
                .windows(2)
                .map(|w| (w[1] as f32 - w[0] as f32).abs())
                .sum();
            diffs / (samples.len() - 1) as f32
        } else {
            0.0
        };

        let (verdict, status) = if loss_pct > 0.0 {
            (
                format!("Hay pérdida de paquetes ({loss_pct:.0}%). Si usas Wi-Fi, prueba acercarte o usar cable."),
                "warn",
            )
        } else if jitter_ms > 10.0 {
            (
                "Tu conexión tiene picos de latencia (jitter alto). Puede sentirse como tirones en juegos.".to_string(),
                "warn",
            )
        } else {
            (
                "Conexión estable y lista para jugar competitivo.".to_string(),
                "ok",
            )
        };

        Ok(NetworkStabilityReport {
            target: host,
            sent,
            received,
            loss_pct,
            min_ms: Some(min_ms),
            avg_ms: Some((avg_ms * 10.0).round() / 10.0),
            max_ms: Some(max_ms),
            jitter_ms: Some((jitter_ms * 10.0).round() / 10.0),
            verdict,
            status: status.to_string(),
        })
    })
    .await
    .map_err(|e| format!("Error probando red: {e}"))?
}

#[tauri::command]
pub async fn get_pcie_aspm_off() -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(|| {
        // 0 = Desactivado (máxima respuesta), 1 = Moderado, 2 = Máximo ahorro
        let val = read_power_ac_value(
            "501a4d13-42af-4429-9fd1-a8218c268e20",
            "ee12f906-d277-404b-b6da-e5fa1a576df5",
        )
        .unwrap_or(1);
        Ok(val == 0)
    })
    .await
    .map_err(|e| format!("Error leyendo PCIe ASPM: {e}"))?
}

#[tauri::command]
pub async fn set_pcie_aspm_off(disable_saving: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let val = if disable_saving { "0" } else { "1" };
        let out = hidden_cmd("powercfg")
            .args([
                "-setacvalueindex",
                "SCHEME_CURRENT",
                "501a4d13-42af-4429-9fd1-a8218c268e20",
                "ee12f906-d277-404b-b6da-e5fa1a576df5",
                val,
            ])
            .output()
            .map_err(|e| format!("Error ejecutando powercfg: {e}"))?;

        if !out.status.success() {
            return Err("No se pudo actualizar el ahorro de energía PCIe.".to_string());
        }

        let _ = hidden_cmd("powercfg").args(["-setactive", "SCHEME_CURRENT"]).output();

        Ok(if disable_saving {
            "Ahorro de energía PCIe desactivado (GPU/NVMe con respuesta inmediata)."
        } else {
            "Ahorro de energía PCIe restaurado a Moderado (defecto)."
        }
        .to_string())
    })
    .await
    .map_err(|e| format!("Error cambiando PCIe ASPM: {e}"))?
}

#[tauri::command]
pub async fn run_ssd_retrim() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
        let out = hidden_cmd("defrag")
            .args([drive.as_str(), "/L"])
            .output()
            .map_err(|e| format!("No se pudo ejecutar defrag: {e}"))?;

        let stdout = String::from_utf8_lossy(&out.stdout).to_lowercase();
        let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();

        if !out.status.success() {
            if stderr.contains("access") || stderr.contains("acceso") || stdout.contains("privileg") {
                return Err("Ejecuta Opti Taim como administrador para aplicar Re-TRIM.".to_string());
            }
            if stdout.contains("not supported") || stdout.contains("no se admite") || stdout.contains("no es compatible") {
                return Err(format!("El disco {drive} no es un SSD o no admite Re-TRIM."));
            }
            return Err(format!("No se pudo optimizar {drive}. Verifica permisos de administrador."));
        }

        Ok(format!("Re-TRIM completado correctamente en {drive} (SSD optimizado)."))
    })
    .await
    .map_err(|e| format!("Error ejecutando Re-TRIM: {e}"))?
}