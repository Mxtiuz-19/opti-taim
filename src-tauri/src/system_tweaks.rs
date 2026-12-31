use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd
}

fn run_hidden(program: &str, args: &[&str]) -> Result<std::process::Output, String> {
    hidden_cmd(program)
        .args(args)
        .output()
        .map_err(|e| format!("Error al ejecutar {}: {}", program, e))
}

#[tauri::command]
pub fn get_power_plan() -> String {
    if let Ok(out) = run_hidden("powercfg", &["/getactivescheme"]) {
        let text = String::from_utf8_lossy(&out.stdout);
        if text.to_lowercase().contains(HIGH_PERF_GUID) {
            return "high".to_string();
        }
        if text.to_lowercase().contains(BALANCED_GUID) {
            return "balanced".to_string();
        }
        if let (Some(start), Some(end)) = (text.find('('), text.rfind(')')) {
            if end > start {
                return text[start + 1..end].to_string();
            }
        }
    }
    "unknown".to_string()
}

#[tauri::command]
pub fn set_power_plan(plan: String) -> Result<String, String> {
    let (guid, label) = match plan.as_str() {
        "balanced" => (BALANCED_GUID, "Equilibrado"),
        "high" => (HIGH_PERF_GUID, "Alto rendimiento"),
        _ => {
            return Err("Plan de energía no válido.".to_string());
        }
    };

    let out = run_hidden("powercfg", &["/setactive", guid])?;
    if out.status.success() {
        Ok(format!("Plan cambiado a {}.", label))
    } else {
        Err(
            "No se pudo cambiar el plan. Verifica si el plan existe o ejecuta como administrador.".to_string()
        )
    }
}

#[tauri::command]
pub async fn create_restore_point(description: String) -> Result<String, String> {
    let safe_desc = if description.trim().is_empty() {
        "PC Optimizer - Respaldo".to_string()
    } else {
        description.trim().replace('\'', "''")
    };

    let script =
        format!("Checkpoint-Computer -Description '{}' -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop", safe_desc);

    let out = run_hidden(
        "powershell",
        &["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script]
    )?;

    if out.status.success() {
        Ok(format!("Punto de restauración creado: \"{}\".", safe_desc))
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if err.is_empty() {
            Err(
                "Acceso denegado. Ejecuta PC Optimizer como administrador y verifica que Protección del sistema esté activada en C:.".to_string()
            )
        } else {
            Err(err)
        }
    }
}

#[tauri::command]
pub fn restart_pc() -> Result<String, String> {
    let out = run_hidden(
        "shutdown",
        &["/r", "/t", "10", "/c", "Reinicio programado por PC Optimizer"]
    )?;

    if out.status.success() {
        Ok("El equipo se reiniciará en 10 segundos.".to_string())
    } else {
        Err("No se pudo programar el reinicio.".to_string())
    }
}

#[tauri::command]
pub fn cancel_restart() -> Result<String, String> {
    let out = run_hidden("shutdown", &["/a"])?;
    if out.status.success() {
        Ok("Reinicio cancelado correctamente.".to_string())
    } else {
        Err("No había ningún reinicio pendiente.".to_string())
    }
}

#[tauri::command]
pub fn set_visual_effects(mode: String) -> Result<String, String> {
    let (fx_setting, min_animate, font_smoothing, label) = match mode.as_str() {
        "performance" => ("2", "0", "0", "Mejor rendimiento"),
        "balanced" => ("3", "0", "2", "Equilibrado (fuentes suaves)"),
        "appearance" => ("1", "1", "2", "Mejor apariencia"),
        _ => {
            return Err("Modo visual no válido.".to_string());
        }
    };

    let cmds: [(&str, &[&str]); 3] = [
        (
            "reg",
            &[
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
                "/v",
                "VisualFXSetting",
                "/t",
                "REG_DWORD",
                "/d",
                fx_setting,
                "/f",
            ],
        ),
        (
            "reg",
            &[
                "add",
                r"HKCU\Control Panel\Desktop\WindowMetrics",
                "/v",
                "MinAnimate",
                "/t",
                "REG_SZ",
                "/d",
                min_animate,
                "/f",
            ],
        ),
        (
            "reg",
            &[
                "add",
                r"HKCU\Control Panel\Desktop",
                "/v",
                "FontSmoothing",
                "/t",
                "REG_SZ",
                "/d",
                font_smoothing,
                "/f",
            ],
        ),
    ];

    for (prog, args) in cmds {
        let out = run_hidden(prog, args)?;
        if !out.status.success() {
            return Err("No se pudieron actualizar los efectos visuales.".to_string());
        }
    }

    Ok(format!("Efectos visuales ajustados a: {}. (Se reflejará al reiniciar sesión o PC.)", label))
}

const ULTIMATE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";

#[tauri::command]
pub fn enable_ultimate_performance() -> Result<String, String> {
    // Duplica el plan oculto de Máximo rendimiento en Windows 10/11
    let dup = run_hidden("powercfg", &["-duplicatescheme", ULTIMATE_GUID])?;
    if !dup.status.success() {
        return Err(
            "No se pudo desbloquear Máximo rendimiento. Ejecuta como administrador.".to_string()
        );
    }

    // Extrae el nuevo GUID creado por Windows para activarlo automáticamente
    let text = String::from_utf8_lossy(&dup.stdout);
    if
        let Some(guid) = text.split_whitespace().find(
            |tok|
                tok.len() == 36 &&
                tok
                    .chars()
                    .filter(|&c| c == '-')
                    .count() == 4
        )
    {
        let act = run_hidden("powercfg", &["/setactive", guid])?;
        if act.status.success() {
            return Ok("Plan Máximo rendimiento desbloqueado y activado.".to_string());
        }
    }

    Ok("Plan Máximo rendimiento desbloqueado (ya aparece en tus planes de energía).".to_string())
}

#[tauri::command]
pub fn set_hibernation(enabled: bool) -> Result<String, String> {
    let flag = if enabled { "on" } else { "off" };
    let out = run_hidden("powercfg", &["-h", flag])?;
    if out.status.success() {
        let msg = if enabled {
            "Hibernación activada."
        } else {
            "Hibernación desactivada (espacio de hiberfil.sys liberado)."
        };
        Ok(msg.to_string())
    } else {
        Err("Requiere ejecutar PC Optimizer como administrador.".to_string())
    }
}

#[tauri::command]
pub fn enable_extreme_performance() -> Result<String, String> {
    // 1. Duplicar y activar el esquema Ultimate Performance si aún no existe
    let dup = run_hidden("powercfg", &["-duplicatescheme", ULTIMATE_GUID])?;
    if !dup.status.success() {
        return Err(
            "Ejecuta PC Optimizer como administrador para activar Rendimiento extremo.".to_string()
        );
    }

    let text = String::from_utf8_lossy(&dup.stdout);
    if
        let Some(guid) = text.split_whitespace().find(
            |tok|
                tok.len() == 36 &&
                tok
                    .chars()
                    .filter(|&c| c == '-')
                    .count() == 4
        )
    {
        let _ = run_hidden("powercfg", &["/setactive", guid]);
    }

    // 2. Ajustes agresivos en el plan activo (solo conectado a corriente / AC)
    let tweaks: [&[&str]; 5] = [
        // CPU mínimo 100%
        &["/setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMIN", "100"],
        // CPU máximo 100%
        &["/setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", "100"],
        // Desactivar suspensión selectiva de USB (0 = Off)
        &[
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "2a737441-1930-4402-8d77-b2bebba308a3",
            "48e6b7a6-50f5-4782-a5d4-53bb8f07e226",
            "0",
        ],
        // Desactivar ahorro de energía PCI Express (0 = Off)
        &["/setacvalueindex", "SCHEME_CURRENT", "SUB_PCIEXPRESS", "ASPM", "0"],
        // Nunca apagar el disco (0 = Nunca)
        &["/setacvalueindex", "SCHEME_CURRENT", "SUB_DISK", "DISKIDLE", "0"],
    ];

    for args in tweaks {
        let _ = run_hidden("powercfg", args);
    }

    // 3. Aplicar cambios inmediatamente
    let apply = run_hidden("powercfg", &["/setactive", "SCHEME_CURRENT"])?;
    if apply.status.success() {
        Ok("Rendimiento extremo activado (CPU 100%, USB/PCIe sin ahorro).".to_string())
    } else {
        Err("Se crearon los valores, pero no se pudo aplicar el plan activo.".to_string())
    }
}

use serde::Deserialize;

#[derive(Deserialize)]
pub struct TournamentOptions {
    game_priority: bool,
    low_latency: bool,
    safe_services: bool,
    disable_printing: bool,
}

#[tauri::command]
pub async fn apply_tournament_tweaks(options: TournamentOptions) -> Result<Vec<String>, String> {
    let mut done = Vec::new();

    if options.game_priority {
        let cmds: [&[&str]; 8] = [
            &[
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
                "/v",
                "GPU Priority",
                "/t",
                "REG_DWORD",
                "/d",
                "8",
                "/f",
            ],
            &[
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
                "/v",
                "Priority",
                "/t",
                "REG_DWORD",
                "/d",
                "6",
                "/f",
            ],
            &[
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
                "/v",
                "Scheduling Category",
                "/t",
                "REG_SZ",
                "/d",
                "High",
                "/f",
            ],
            &[
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
                "/v",
                "SFIO Priority",
                "/t",
                "REG_SZ",
                "/d",
                "High",
                "/f",
            ],
            &[
                "add",
                r"HKCU\System\GameConfigStore",
                "/v",
                "GameDVR_Enabled",
                "/t",
                "REG_DWORD",
                "/d",
                "0",
                "/f",
            ],
            &[
                "add",
                r"HKCU\System\GameConfigStore",
                "/v",
                "GameDVR_FSEBehaviorMode",
                "/t",
                "REG_DWORD",
                "/d",
                "2",
                "/f",
            ],
            &[
                "add",
                r"HKCU\System\GameConfigStore",
                "/v",
                "GameDVR_HonorUserFSEBehaviorMode",
                "/t",
                "REG_DWORD",
                "/d",
                "1",
                "/f",
            ],
            &[
                "add",
                r"HKCU\System\GameConfigStore",
                "/v",
                "GameDVR_DXGIHonorFSEWindowsCompatible",
                "/t",
                "REG_DWORD",
                "/d",
                "1",
                "/f",
            ],
        ];
        for args in cmds {
            let _ = run_hidden("reg", args);
        }
        done.push("Prioridad para juegos y Game DVR Off aplicados.".to_string());
    }

    if options.low_latency {
        let _ = run_hidden(
            "reg",
            &[
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
                "/v",
                "NetworkThrottlingIndex",
                "/t",
                "REG_DWORD",
                "/d",
                "10",
                "/f",
            ]
        );
        let _ = run_hidden(
            "reg",
            &[
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
                "/v",
                "SystemResponsiveness",
                "/t",
                "REG_DWORD",
                "/d",
                "10",
                "/f",
            ]
        );
        done.push("Baja latencia de CPU y red aplicada.".to_string());

        let _ = run_hidden(
            "reg",
            &[
                "add",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
                "/v",
                "PowerThrottlingOff",
                "/t",
                "REG_DWORD",
                "/d",
                "1",
                "/f",
            ]
        );
    }

    if options.safe_services {
        let services = [
            "SysMain",
            "DiagTrack",
            "wisvc",
            "Fax",
            "WerSvc",
            "icssvc",
            "Wecsvc",
            "MapsBroker",
            "dmwappushservice",
            "diagsvc",
            "diagnosticshub.standardcollector.service",
            "WdiServiceHost",
            "WdiSystemHost",
            "GraphicsPerfSvc",
        ];
        for svc in services {
            let _ = run_hidden("sc", &["config", svc, "start=", "disabled"]);
            let _ = run_hidden("sc", &["stop", svc]);
        }
        done.push(
            "14 servicios en segundo plano desactivados (Bluetooth y notificaciones siguen intactos).".to_string()
        );
    }

    if options.disable_printing {
        for svc in ["Spooler", "PrintNotify"] {
            let _ = run_hidden("sc", &["config", svc, "start=", "disabled"]);
            let _ = run_hidden("sc", &["stop", svc]);
        }
        done.push("Servicios de impresión desactivados.".to_string());
    }

    if done.is_empty() {
        done.push("No seleccionaste ninguna opción.".to_string());
    }

    Ok(done)
}
#[tauri::command]
pub fn enable_fast_response() -> Result<String, String> {
    let cmds: [&[&str]; 4] = [
        &[
            "add",
            r"HKCU\Control Panel\Desktop",
            "/v",
            "MenuShowDelay",
            "/t",
            "REG_SZ",
            "/d",
            "0",
            "/f",
        ],
        &[
            "add",
            r"HKCU\Control Panel\Desktop",
            "/v",
            "AutoEndTasks",
            "/t",
            "REG_SZ",
            "/d",
            "1",
            "/f",
        ],
        &[
            "add",
            r"HKCU\Control Panel\Desktop",
            "/v",
            "WaitToKillAppTimeout",
            "/t",
            "REG_SZ",
            "/d",
            "2000",
            "/f",
        ],
        &[
            "add",
            r"HKLM\SYSTEM\CurrentControlSet\Control",
            "/v",
            "WaitToKillServiceTimeout",
            "/t",
            "REG_SZ",
            "/d",
            "2000",
            "/f",
        ],
    ];
    for args in cmds {
        let _ = run_hidden("reg", args);
    }
    Ok("Menús instantáneos y apagado rápido activados.".to_string())
}
#[tauri::command]
pub async fn restore_tournament_defaults() -> Result<String, String> {
    let reg_cmds: [&[&str]; 7] = [
        &[
            "add",
            r"HKCU\System\GameConfigStore",
            "/v",
            "GameDVR_Enabled",
            "/t",
            "REG_DWORD",
            "/d",
            "1",
            "/f",
        ],
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
            "/v",
            "NetworkThrottlingIndex",
            "/t",
            "REG_DWORD",
            "/d",
            "10",
            "/f",
        ],
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
            "/v",
            "SystemResponsiveness",
            "/t",
            "REG_DWORD",
            "/d",
            "20",
            "/f",
        ],
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
            "/v",
            "GPU Priority",
            "/t",
            "REG_DWORD",
            "/d",
            "8",
            "/f",
        ],
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
            "/v",
            "Priority",
            "/t",
            "REG_DWORD",
            "/d",
            "2",
            "/f",
        ],
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
            "/v",
            "Scheduling Category",
            "/t",
            "REG_SZ",
            "/d",
            "Medium",
            "/f",
        ],
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
            "/v",
            "SFIO Priority",
            "/t",
            "REG_SZ",
            "/d",
            "Normal",
            "/f",
        ],
    ];
    for args in reg_cmds {
        let _ = run_hidden("reg", args);
    }

    // Restaurar servicios clave
    for svc in ["SysMain", "Spooler"] {
        let _ = run_hidden("sc", &["config", svc, "start=", "auto"]);
        let _ = run_hidden("sc", &["start", svc]);
    }
    for svc in [
        "DiagTrack",
        "wisvc",
        "Fax",
        "WerSvc",
        "icssvc",
        "Wecsvc",
        "PrintNotify",
        "MapsBroker",
        "dmwappushservice",
        "diagsvc",
        "diagnosticshub.standardcollector.service",
        "WdiServiceHost",
        "WdiSystemHost",
        "GraphicsPerfSvc",
    ] {
        let _ = run_hidden("sc", &["config", svc, "start=", "demand"]);
    }

    Ok("Valores de fábrica de Windows restaurados.".to_string())
}

#[tauri::command]
pub fn apply_gpu_tweak(vendor: String) -> Result<String, String> {
    match vendor.as_str() {
        "intel" => {
            let paths = [
                r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerSettings\44f3beca-a7c0-460e-9df2-bb8b99e0cba6\3619c3f2-afb2-4afc-b0e9-e7fef372de36\DefaultPowerSchemeValues\381b4222-f694-41f0-9685-ff5bb260df2e",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerSettings\44f3beca-a7c0-460e-9df2-bb8b99e0cba6\3619c3f2-afb2-4afc-b0e9-e7fef372de36\DefaultPowerSchemeValues\8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c",
            ];
            for p in paths {
                let _ = run_hidden(
                    "reg",
                    &["add", p, "/v", "ACSettingIndex", "/t", "REG_DWORD", "/d", "100", "/f"]
                );
                let _ = run_hidden(
                    "reg",
                    &["add", p, "/v", "DCSettingIndex", "/t", "REG_DWORD", "/d", "100", "/f"]
                );
            }
            Ok(
                "Optimización Intel HD/UHD aplicada (reinicia el PC para notar el efecto).".to_string()
            )
        }
        "nvidia" => {
            let paths = [
                r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\Power",
                r"HKLM\SYSTEM\CurrentControlSet\Services\nvlddmkm",
            ];
            for p in paths {
                let _ = run_hidden(
                    "reg",
                    &[
                        "add",
                        p,
                        "/v",
                        "RmGpsPsEnablePerCpuCoreDpc",
                        "/t",
                        "REG_DWORD",
                        "/d",
                        "1",
                        "/f",
                    ]
                );
            }
            let _ = run_hidden(
                "reg",
                &[
                    "add",
                    r"HKLM\SYSTEM\CurrentControlSet\Services\nvlddmkm\Parameters",
                    "/v",
                    "ThreadPriority",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "31",
                    "/f",
                ]
            );
            Ok("Optimización NVIDIA (DPC + ThreadPriority) aplicada. Reinicia el PC.".to_string())
        }
        "amd" => {
            let _ = run_hidden(
                "reg",
                &[
                    "add",
                    r"HKLM\SYSTEM\CurrentControlSet\Services\amdkmdap\Parameters",
                    "/v",
                    "ThreadPriority",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "31",
                    "/f",
                ]
            );
            let _ = run_hidden(
                "reg",
                &[
                    "add",
                    r"HKCU\Software\AMD\CN",
                    "/v",
                    "GameMode",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "1",
                    "/f",
                ]
            );
            let _ = run_hidden(
                "reg",
                &[
                    "add",
                    r"HKCU\Software\AMD\CN",
                    "/v",
                    "BoostMode",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "1",
                    "/f",
                ]
            );
            Ok(
                "Optimización AMD (ThreadPriority + GameMode/Boost) aplicada. Reinicia el PC.".to_string()
            )
        }
        _ => Err("Fabricante de GPU no válido.".to_string()),
    }
}

#[tauri::command]
pub fn apply_network_tweaks(_qos_fortnite: bool) -> Result<String, String> {
    // 1. Prioridad de resolución de nombres (DNS / hosts antes de NetBIOS)
    let sp = r"HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider";
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "Class", "/t", "REG_DWORD", "/d", "8", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "DnsPriority", "/t", "REG_DWORD", "/d", "6", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "HostsPriority", "/t", "REG_DWORD", "/d", "5", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "LocalPriority", "/t", "REG_DWORD", "/d", "4", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "NetbtPriority", "/t", "REG_DWORD", "/d", "7", "/f"])
        .output();

    // 2. Mantener estabilidad TCP y velocidad completa (300+ Mbps)
    let _ = hidden_cmd("netsh")
        .args(["int", "tcp", "set", "global", "autotuninglevel=normal"])
        .output();
    let _ = hidden_cmd("netsh").args(["int", "tcp", "set", "global", "rss=enabled"]).output();

    // 3. Quitar posibles causas de pérdida de paquetes / cortes de red
    let _ = hidden_cmd("reg")
        .args([
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
            "/v",
            "NetworkThrottlingIndex",
            "/t",
            "REG_DWORD",
            "/d",
            "10",
            "/f",
        ])
        .output();
    let _ = hidden_cmd("reg")
        .args(["delete", r"HKLM\SOFTWARE\Policies\Microsoft\Windows\QoS\Fortnite", "/f"])
        .output();

    // 4. Wi-Fi en Máximo Rendimiento (sin ahorro de energía en la antena)
    let _ = hidden_cmd("powercfg")
        .args([
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1",
            "12bbebe6-58d6-4636-95bb-3217ef867c1a",
            "0",
        ])
        .output();
    let _ = hidden_cmd("powercfg").args(["/setactive", "SCHEME_CURRENT"]).output();

    // 5. Desactivar ahorro de energía / EEE solo en adaptadores físicos activos (sin reiniciar la red)
    let ps =
        r#"
Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {
    $name = $_.Name
    Disable-NetAdapterPowerManagement -Name $name -ErrorAction SilentlyContinue
    Get-NetAdapterAdvancedProperty -Name $name -ErrorAction SilentlyContinue |
        Where-Object { $_.DisplayName -match 'Energy.*Efficient|Green Ethernet|Power Saving|Ahorro de energ' } |
        ForEach-Object {
            Set-NetAdapterAdvancedProperty -Name $name -DisplayName $_.DisplayName -RegistryValue 0 -NoRestart -ErrorAction SilentlyContinue
        }
}
ipconfig /flushdns | Out-Null
"#;
    let _ = hidden_cmd("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .output();

    Ok(
        "Red y Wi-Fi optimizados para estabilidad (sin ahorro de energía, TCP Auto-Tuning normal y RSS activo).".to_string()
    )
}

#[tauri::command]
pub fn restore_network_defaults() -> Result<String, String> {
    // Restaurar Tcpip\ServiceProvider por defecto de Windows
    let sp = r"HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider";
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "Class", "/t", "REG_DWORD", "/d", "8", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "DnsPriority", "/t", "REG_DWORD", "/d", "2000", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "HostsPriority", "/t", "REG_DWORD", "/d", "500", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "LocalPriority", "/t", "REG_DWORD", "/d", "499", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args(["add", sp, "/v", "NetbtPriority", "/t", "REG_DWORD", "/d", "2001", "/f"])
        .output();

    // Eliminar política QoS vieja y restaurar NetworkThrottlingIndex estable
    let _ = hidden_cmd("reg")
        .args(["delete", r"HKLM\SOFTWARE\Policies\Microsoft\Windows\QoS\Fortnite", "/f"])
        .output();
    let _ = hidden_cmd("reg")
        .args([
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
            "/v",
            "NetworkThrottlingIndex",
            "/t",
            "REG_DWORD",
            "/d",
            "10",
            "/f",
        ])
        .output();

    // Restaurar TCP estándar y ahorro de energía en adaptadores físicos
    let _ = hidden_cmd("netsh")
        .args(["int", "tcp", "set", "global", "autotuninglevel=normal"])
        .output();
    let _ = hidden_cmd("netsh").args(["int", "tcp", "set", "global", "rss=enabled"]).output();
    let _ = hidden_cmd("powercfg")
        .args([
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1",
            "12bbebe6-58d6-4636-95bb-3217ef867c1a",
            "0",
        ])
        .output();
    let _ = hidden_cmd("powercfg").args(["/setactive", "SCHEME_CURRENT"]).output();

    let ps =
        r#"
Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {
    Enable-NetAdapterPowerManagement -Name $_.Name -ErrorAction SilentlyContinue
}
ipconfig /flushdns | Out-Null
"#;
    let _ = hidden_cmd("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .output();

    Ok("Valores de red restaurados correctamente.".to_string())
}

#[tauri::command]
pub async fn optimize_lan_network() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let sp = r"HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider";
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "Class", "/t", "REG_DWORD", "/d", "8", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "DnsPriority", "/t", "REG_DWORD", "/d", "6", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "HostsPriority", "/t", "REG_DWORD", "/d", "5", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "LocalPriority", "/t", "REG_DWORD", "/d", "4", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "NetbtPriority", "/t", "REG_DWORD", "/d", "7", "/f"])
            .output();

        // Estabilidad TCP y velocidad completa (sin DSCP 46 ni NetworkThrottlingIndex extremo)
        let _ = hidden_cmd("netsh")
            .args(["int", "tcp", "set", "global", "autotuninglevel=normal"])
            .output();
        let _ = hidden_cmd("netsh").args(["int", "tcp", "set", "global", "rss=enabled"]).output();
        let _ = hidden_cmd("reg")
            .args(["delete", r"HKLM\SOFTWARE\Policies\Microsoft\Windows\QoS\Fortnite", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args([
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
                "/v",
                "NetworkThrottlingIndex",
                "/t",
                "REG_DWORD",
                "/d",
                "10",
                "/f",
            ])
            .output();

        let ps = r#"
$adapters = @(Get-NetAdapter -Physical -ErrorAction SilentlyContinue |
    Where-Object {
        $_.Status -eq 'Up' -and (
            $_.PhysicalMediaType -match '802\.3|Ethernet' -or
            $_.MediaType -match '802\.3' -or
            $_.InterfaceDescription -match 'Ethernet|Gigabit|PCIe.*GbE|LAN'
        )
    })
$names = @()
foreach ($a in $adapters) {
    $name = $a.Name
    $names += $name
    Disable-NetAdapterPowerManagement -Name $name -ErrorAction SilentlyContinue
    Get-NetAdapterAdvancedProperty -Name $name -ErrorAction SilentlyContinue |
        Where-Object { $_.DisplayName -match 'Energy.*Efficient|Green Ethernet|Gigabit Lite|Power Saving|Ahorro de energ' } |
        ForEach-Object {
            Set-NetAdapterAdvancedProperty -Name $name -DisplayName $_.DisplayName -RegistryValue 0 -NoRestart -ErrorAction SilentlyContinue
        }
}
ipconfig /flushdns | Out-Null
$names -join ', '
"#;

        let out = hidden_cmd("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
            .output()
            .map_err(|e| format!("Error optimizando LAN: {}", e))?;
        let names = String::from_utf8_lossy(&out.stdout).trim().to_string();

        if names.is_empty() {
            Ok("No se detectó un cable Ethernet activo. Ajustes TCP seguros aplicados.".to_string())
        } else {
            Ok(format!("LAN optimizada en ({}): ahorro de energía y EEE desactivados, TCP normal y RSS activo.", names))
        }
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub async fn optimize_wifi_network() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let sp = r"HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider";
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "Class", "/t", "REG_DWORD", "/d", "8", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "DnsPriority", "/t", "REG_DWORD", "/d", "6", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "HostsPriority", "/t", "REG_DWORD", "/d", "5", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "LocalPriority", "/t", "REG_DWORD", "/d", "4", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args(["add", sp, "/v", "NetbtPriority", "/t", "REG_DWORD", "/d", "7", "/f"])
            .output();

        // Estabilidad TCP y velocidad completa
        let _ = hidden_cmd("netsh")
            .args(["int", "tcp", "set", "global", "autotuninglevel=normal"])
            .output();
        let _ = hidden_cmd("netsh").args(["int", "tcp", "set", "global", "rss=enabled"]).output();
        let _ = hidden_cmd("reg")
            .args(["delete", r"HKLM\SOFTWARE\Policies\Microsoft\Windows\QoS\Fortnite", "/f"])
            .output();
        let _ = hidden_cmd("reg")
            .args([
                "add",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
                "/v",
                "NetworkThrottlingIndex",
                "/t",
                "REG_DWORD",
                "/d",
                "10",
                "/f",
            ])
            .output();

        // Wi-Fi en Máximo Rendimiento (solo enchufado, para cuidar la batería en laptops)
        let _ = hidden_cmd("powercfg")
            .args([
                "/setacvalueindex",
                "SCHEME_CURRENT",
                "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1",
                "12bbebe6-58d6-4636-95bb-3217ef867c1a",
                "0",
            ])
            .output();
        let _ = hidden_cmd("powercfg").args(["/setactive", "SCHEME_CURRENT"]).output();

        let ps = r#"
$adapters = @(Get-NetAdapter -Physical -ErrorAction SilentlyContinue |
    Where-Object {
        $_.Status -eq 'Up' -and (
            $_.PhysicalMediaType -match '802\.11|Wireless|Wi-Fi' -or
            $_.MediaType -match '802\.11' -or
            $_.InterfaceDescription -match 'Wi-Fi|Wireless|802\.11|WLAN'
        )
    })
$names = @()
foreach ($a in $adapters) {
    $name = $a.Name
    $names += $name
    Disable-NetAdapterPowerManagement -Name $name -ErrorAction SilentlyContinue
    Get-NetAdapterAdvancedProperty -Name $name -ErrorAction SilentlyContinue |
        Where-Object { $_.DisplayName -match 'Power Saving|Ahorro de energ|MIMO Power Save' } |
        ForEach-Object {
            Set-NetAdapterAdvancedProperty -Name $name -DisplayName $_.DisplayName -RegistryValue 0 -NoRestart -ErrorAction SilentlyContinue
        }
}
ipconfig /flushdns | Out-Null
$names -join ', '
"#;

        let out = hidden_cmd("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
            .output()
            .map_err(|e| format!("Error optimizando Wi-Fi: {}", e))?;
        let names = String::from_utf8_lossy(&out.stdout).trim().to_string();

        if names.is_empty() {
            Ok("No se detectó una red Wi-Fi activa. Plan de energía y TCP seguros aplicados.".to_string())
        } else {
            Ok(format!("Wi-Fi optimizado en ({}): Máximo Rendimiento, sin ahorro de energía y TCP estable.", names))
        }
    })
    .await
    .map_err(|e| format!("Error de hilo: {}", e))?
}

#[tauri::command]
pub fn apply_svchost_tweak() -> Result<String, String> {
    let sys = sysinfo::System::new_all().map_err(|e| format!("Error leyendo RAM: {}", e))?;
    let ram_kb = sys.total_memory() / 1024;
    let key = r"HKLM\SYSTEM\ControlSet001\Control";
    let val = ram_kb.to_string();

    let out = std::process::Command
        ::new("reg")
        .args(["add", key, "/v", "SvcHostSplitThresholdInKB", "/t", "REG_DWORD", "/d", &val, "/f"])
        .output()
        .map_err(|e| format!("Error ejecutando reg: {}", e))?;

    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }

    let ram_gb = ((ram_kb as f64) / 1024.0 / 1024.0).round();
    Ok(format!("SvcHost ajustado a tu RAM (~{} GB). Reinicia para aplicar.", ram_gb))
}

#[tauri::command]
pub fn restore_svchost_default() -> Result<String, String> {
    let out = std::process::Command
        ::new("reg")
        .args([
            "add",
            r"HKLM\SYSTEM\ControlSet001\Control",
            "/v",
            "SvcHostSplitThresholdInKB",
            "/t",
            "REG_DWORD",
            "/d",
            "380000",
            "/f",
        ])
        .output()
        .map_err(|e| format!("Error ejecutando reg: {}", e))?;

    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }

    Ok("SvcHost restaurado al valor por defecto de Windows.".to_string())
}

#[tauri::command]
pub fn apply_privacy_tweaks(explorer_this_pc: bool, clear_recent: bool) -> Result<String, String> {
    let run_reg = |args: &[&str]| {
        let _ = hidden_cmd("reg").args(args).output();
    };

    // Publicidad, Bing/Cortana en Inicio y sugerencias silenciosas
    run_reg(
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
            "/v",
            "Enabled",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search",
            "/v",
            "AllowCortana",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search",
            "/v",
            "DisableWebSearch",
            "/t",
            "REG_DWORD",
            "/d",
            "1",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Search",
            "/v",
            "BingSearchEnabled",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKCU\Software\Microsoft\Siuf\Rules",
            "/v",
            "PeriodInNanoSeconds",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent",
            "/v",
            "DisableWindowsConsumerFeatures",
            "/t",
            "REG_DWORD",
            "/d",
            "1",
            "/f",
        ]
    );

    for name in [
        "ContentDeliveryAllowed",
        "OemPreInstalledAppsEnabled",
        "PreInstalledAppsEnabled",
        "PreInstalledAppsEverEnabled",
        "SilentInstalledAppsEnabled",
        "SystemPaneSuggestionsEnabled",
    ] {
        run_reg(
            &[
                "add",
                r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                "/v",
                name,
                "/t",
                "REG_DWORD",
                "/d",
                "0",
                "/f",
            ]
        );
    }

    // Telemetría básica y barra de Personas
    run_reg(
        &[
            "add",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            "/v",
            "AllowTelemetry",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced\People",
            "/v",
            "PeopleBand",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
    );

    // Explorador en "Este equipo"
    if explorer_this_pc {
        run_reg(
            &[
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "/v",
                "LaunchTo",
                "/t",
                "REG_DWORD",
                "/d",
                "1",
                "/f",
            ]
        );
    }

    // Limpiar historial de archivos recientes
    if clear_recent {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = std::path::Path
                ::new(&appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Recent")
                .join("AutomaticDestinations");
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if
                        path.extension().and_then(|s| s.to_str()) ==
                        Some("automaticDestinations-ms")
                    {
                        let _ = std::fs::remove_file(path);
                    }
                }
            }
        }
    }

    Ok("Privacidad y ajustes ligeros aplicados.".to_string())
}

#[tauri::command]
pub fn restore_privacy_defaults() -> Result<String, String> {
    let run_reg = |args: &[&str]| {
        let _ = hidden_cmd("reg").args(args).output();
    };

    run_reg(
        &[
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
            "/v",
            "Enabled",
            "/t",
            "REG_DWORD",
            "/d",
            "1",
            "/f",
        ]
    );
    run_reg(
        &[
            "delete",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search",
            "/v",
            "AllowCortana",
            "/f",
        ]
    );
    run_reg(
        &[
            "delete",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search",
            "/v",
            "DisableWebSearch",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Search",
            "/v",
            "BingSearchEnabled",
            "/t",
            "REG_DWORD",
            "/d",
            "1",
            "/f",
        ]
    );
    run_reg(
        &[
            "delete",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent",
            "/v",
            "DisableWindowsConsumerFeatures",
            "/f",
        ]
    );
    run_reg(
        &[
            "delete",
            r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            "/v",
            "AllowTelemetry",
            "/f",
        ]
    );
    run_reg(
        &[
            "add",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "/v",
            "LaunchTo",
            "/t",
            "REG_DWORD",
            "/d",
            "2",
            "/f",
        ]
    );

    Ok("Privacidad y Explorador restaurados por defecto.".to_string())
}

#[tauri::command]
pub fn apply_input_lag_tweaks(disable_mouse_accel: bool) -> Result<String, String> {
    let run_reg = |args: &[&str]| {
        let _ = hidden_cmd("reg").args(args).output();
    };

    // Teclado (sin tocar Bloq Num)
    let kb = r"HKCU\Control Panel\Keyboard";
    run_reg(&["add", kb, "/v", "KeyboardDelay", "/t", "REG_SZ", "/d", "0", "/f"]);
    run_reg(&["add", kb, "/v", "KeyboardSpeed", "/t", "REG_SZ", "/d", "31", "/f"]);

    let kb_resp = r"HKCU\Control Panel\Accessibility\Keyboard Response";
    run_reg(&["add", kb_resp, "/v", "Flags", "/t", "REG_DWORD", "/d", "0", "/f"]);
    run_reg(&["add", kb_resp, "/v", "DelayBeforeAcceptance", "/t", "REG_SZ", "/d", "0", "/f"]);
    run_reg(&["add", kb_resp, "/v", "Last BounceKey Setting", "/t", "REG_DWORD", "/d", "0", "/f"]);
    run_reg(&["add", kb_resp, "/v", "Last Valid Delay", "/t", "REG_DWORD", "/d", "0", "/f"]);
    run_reg(&["add", kb_resp, "/v", "Last Valid Repeat", "/t", "REG_DWORD", "/d", "0", "/f"]);
    run_reg(&["add", kb_resp, "/v", "Last Valid Wait", "/t", "REG_DWORD", "/d", "0", "/f"]);

    // Tolerancia de latencia del monitor (DXGKrnl)
    let dxg = r"HKLM\SYSTEM\CurrentControlSet\Services\DXGKrnl";
    run_reg(&["add", dxg, "/v", "MonitorLatencyTolerance", "/t", "REG_DWORD", "/d", "0", "/f"]);
    run_reg(
        &["add", dxg, "/v", "MonitorRefreshLatencyTolerance", "/t", "REG_DWORD", "/d", "0", "/f"]
    );

    // Desactivar suspensión selectiva USB en el plan activo
    let _ = std::process::Command
        ::new("powercfg")
        .args([
            "-setacvalueindex",
            "SCHEME_CURRENT",
            "2a737441-1930-4402-8d77-b2bebba308a3",
            "48e6b7a6-50f5-4782-a5d4-53bb8f07e226",
            "0",
        ])
        .output();
    let _ = hidden_cmd("powercfg").args(["-setactive", "SCHEME_CURRENT"]).output();

    // Opcional: quitar aceleración del mouse ("Mejorar precisión del puntero")
    if disable_mouse_accel {
        let mouse = r"HKCU\Control Panel\Mouse";
        run_reg(&["add", mouse, "/v", "MouseSpeed", "/t", "REG_SZ", "/d", "0", "/f"]);
        run_reg(&["add", mouse, "/v", "MouseThreshold1", "/t", "REG_SZ", "/d", "0", "/f"]);
        run_reg(&["add", mouse, "/v", "MouseThreshold2", "/t", "REG_SZ", "/d", "0", "/f"]);
    }

    Ok(
        "Ajustes de baja latencia aplicados (reinicia o cierra sesión para teclado/mouse).".to_string()
    )
}

#[tauri::command]
pub fn restore_input_lag_defaults() -> Result<String, String> {
    let run_reg = |args: &[&str]| {
        let _ = hidden_cmd("reg").args(args).output();
    };

    let kb = r"HKCU\Control Panel\Keyboard";
    run_reg(&["add", kb, "/v", "KeyboardDelay", "/t", "REG_SZ", "/d", "1", "/f"]);
    run_reg(&["add", kb, "/v", "KeyboardSpeed", "/t", "REG_SZ", "/d", "31", "/f"]);

    let kb_resp = r"HKCU\Control Panel\Accessibility\Keyboard Response";
    run_reg(&["add", kb_resp, "/v", "Flags", "/t", "REG_DWORD", "/d", "126", "/f"]);

    let dxg = r"HKLM\SYSTEM\CurrentControlSet\Services\DXGKrnl";
    run_reg(&["delete", dxg, "/v", "MonitorLatencyTolerance", "/f"]);
    run_reg(&["delete", dxg, "/v", "MonitorRefreshLatencyTolerance", "/f"]);

    let _ = std::process::Command
        ::new("powercfg")
        .args([
            "-setacvalueindex",
            "SCHEME_CURRENT",
            "2a737441-1930-4402-8d77-b2bebba308a3",
            "48e6b7a6-50f5-4782-a5d4-53bb8f07e226",
            "1",
        ])
        .output();
    let _ = hidden_cmd("powercfg").args(["-setactive", "SCHEME_CURRENT"]).output();

    let mouse = r"HKCU\Control Panel\Mouse";
    run_reg(&["add", mouse, "/v", "MouseSpeed", "/t", "REG_SZ", "/d", "1", "/f"]);
    run_reg(&["add", mouse, "/v", "MouseThreshold1", "/t", "REG_SZ", "/d", "6", "/f"]);
    run_reg(&["add", mouse, "/v", "MouseThreshold2", "/t", "REG_SZ", "/d", "10", "/f"]);

    Ok("Ajustes de teclado, monitor, USB y mouse restaurados por defecto.".to_string())
}

#[tauri::command]
pub fn apply_mpo_hags(disable_mpo: bool, enable_hags: bool) -> Result<String, String> {
    let dwm_key = r"HKLM\SOFTWARE\Microsoft\Windows\Dwm";
    let gpu_key = r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers";

    let run_reg = |args: &[&str], allow_missing: bool| -> Result<(), String> {
        let out = hidden_cmd("reg")
            .args(args)
            .output()
            .map_err(|e| format!("No se pudo ejecutar reg: {e}"))?;
        if !out.status.success() && !allow_missing {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err.is_empty() {
                "Acceso denegado. Ejecuta Opti Taim como administrador.".to_string()
            } else {
                err
            });
        }
        Ok(())
    };

    // MPO (clave oficial: HKLM\SOFTWARE\Microsoft\Windows\Dwm -> OverlayTestMode = 5)
    if disable_mpo {
        run_reg(
            &["add", dwm_key, "/v", "OverlayTestMode", "/t", "REG_DWORD", "/d", "5", "/f"],
            false
        )?;
    } else {
        run_reg(&["delete", dwm_key, "/v", "OverlayTestMode", "/f"], true)?;
    }
    // Limpia la clave antigua que no coincidía con get_tweaks_state
    let _ = run_reg(&["delete", gpu_key, "/v", "DisableMultiplaneOverlay", "/f"], true);

    // HAGS (2 = activado, 1 = desactivado por defecto)
    let hags = if enable_hags { "2" } else { "1" };
    run_reg(
        &["add", gpu_key, "/v", "HwSchMode", "/t", "REG_DWORD", "/d", hags, "/f"],
        false
    )?;

    let mpo_txt = if disable_mpo { "MPO desactivado" } else { "MPO activo (defecto)" };
    let hags_txt = if enable_hags { "HAGS activado" } else { "HAGS desactivado (defecto)" };
    Ok(format!("{mpo_txt} · {hags_txt}. Reinicia para que surtan efecto."))
}

#[tauri::command]
pub async fn apply_extra_gaming_tweaks(
    disable_bg_apps: bool,
    disable_power_throttling: bool,
    disable_transparency: bool,
    limit_defender_cpu: bool,
    disable_fso: bool
) -> Result<String, String> {
    tauri::async_runtime
        ::spawn_blocking(move || {
            let mut applied: Vec<&str> = Vec::new();

            if disable_bg_apps {
                let _ = hidden_cmd("reg")
                    .args([
                        "add",
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
                        "/v",
                        "GlobalUserDisabled",
                        "/t",
                        "REG_DWORD",
                        "/d",
                        "1",
                        "/f",
                    ])
                    .output();
                applied.push("Apps en segundo plano Off");
            }

            if disable_power_throttling {
                let _ = hidden_cmd("reg")
                    .args([
                        "add",
                        r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
                        "/v",
                        "PowerThrottlingOff",
                        "/t",
                        "REG_DWORD",
                        "/d",
                        "1",
                        "/f",
                    ])
                    .output();
                applied.push("Power Throttling Off");
            }

            if disable_transparency {
                let _ = hidden_cmd("reg")
                    .args([
                        "add",
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                        "/v",
                        "EnableTransparency",
                        "/t",
                        "REG_DWORD",
                        "/d",
                        "0",
                        "/f",
                    ])
                    .output();
                applied.push("Transparencias Off");
            }

            if limit_defender_cpu {
                let _ = hidden_cmd("powershell")
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-WindowStyle",
                        "Hidden",
                        "-Command",
                        "Set-MpPreference -ScanAvgCPULoadFactor 30 -ErrorAction SilentlyContinue",
                    ])
                    .output();
                applied.push("Defender máx 30% CPU");
            }

            if disable_fso {
                let _ = hidden_cmd("reg")
                    .args([
                        "add",
                        r"HKCU\System\GameConfigStore",
                        "/v",
                        "GameDVR_FSEBehavior",
                        "/t",
                        "REG_DWORD",
                        "/d",
                        "2",
                        "/f",
                    ])
                    .output();
                applied.push("FSO desactivado");
            }

            if applied.is_empty() {
                return Ok("No seleccionaste ninguna opción.".to_string());
            }

            Ok(format!("Aplicado: {}.", applied.join(", ")))
        }).await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn restore_extra_gaming_tweaks() -> Result<String, String> {
    tauri::async_runtime
        ::spawn_blocking(move || {
            let _ = hidden_cmd("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
                    "/v",
                    "GlobalUserDisabled",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "0",
                    "/f",
                ])
                .output();

            let _ = hidden_cmd("reg")
                .args([
                    "add",
                    r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
                    "/v",
                    "PowerThrottlingOff",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "0",
                    "/f",
                ])
                .output();

            let _ = hidden_cmd("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                    "/v",
                    "EnableTransparency",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "1",
                    "/f",
                ])
                .output();

            let _ = hidden_cmd("powershell")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    "Set-MpPreference -ScanAvgCPULoadFactor 50 -ErrorAction SilentlyContinue",
                ])
                .output();

            let _ = hidden_cmd("reg")
                .args([
                    "add",
                    r"HKCU\System\GameConfigStore",
                    "/v",
                    "GameDVR_FSEBehavior",
                    "/t",
                    "REG_DWORD",
                    "/d",
                    "0",
                    "/f",
                ])
                .output();

            Ok("✓ Valores extra de Windows restaurados a fábrica.".to_string())
        }).await
        .map_err(|e| e.to_string())?
}

#[derive(serde::Serialize)]
pub struct TweaksState {
    pub game_priority: bool,
    pub low_latency: bool,
    pub safe_services: bool,
    pub disable_printing: bool,
    pub disable_mpo: bool,
    pub enable_hags: bool,
    pub bg_apps_off: bool,
    pub power_throttling_off: bool,
    pub transparency_off: bool,
    pub defender_cap_on: bool,
    pub fso_off: bool,
    pub explorer_this_pc: bool,
    pub mouse_accel_off: bool,
    pub high_power: bool,
}

fn read_reg_dword(key: &str, value_name: &str) -> Option<u32> {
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

fn read_reg_sz(key: &str, value_name: &str) -> Option<String> {
    let out = hidden_cmd("reg").args(["query", key, "/v", value_name]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let txt = String::from_utf8_lossy(&out.stdout);
    for line in txt.lines() {
        if line.contains("REG_SZ") {
            return line.split_whitespace().last().map(|s| s.to_string());
        }
    }
    None
}

fn is_service_disabled(service: &str) -> bool {
    let out = match hidden_cmd("sc").args(["qc", service]).output() {
        Ok(o) if o.status.success() => o,
        _ => return false,
    };
    let txt = String::from_utf8_lossy(&out.stdout).to_uppercase();
    txt.contains("DISABLED")
}

#[tauri::command]
pub async fn get_tweaks_state() -> Result<TweaksState, String> {
    tauri::async_runtime
        ::spawn_blocking(move || {
            let game_priority = read_reg_dword(
                r"HKCU\System\GameConfigStore",
                "GameDVR_Enabled"
            )
                .map(|v| v == 0)
                .unwrap_or(false);

            let low_latency = read_reg_dword(
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
                "SystemResponsiveness"
            )
                .map(|v| v <= 10)
                .unwrap_or(false);

            let safe_services = is_service_disabled("SysMain") && is_service_disabled("DiagTrack");

            let disable_printing = is_service_disabled("Spooler");

            let disable_mpo = read_reg_dword(
                r"HKLM\SOFTWARE\Microsoft\Windows\Dwm",
                "OverlayTestMode"
            )
                .map(|v| v == 5)
                .unwrap_or(false);

            let enable_hags = read_reg_dword(
                r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                "HwSchMode"
            )
                .map(|v| v == 2)
                .unwrap_or(false);

            let bg_apps_off = read_reg_dword(
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
                "GlobalUserDisabled"
            )
                .map(|v| v == 1)
                .unwrap_or(false);

            let power_throttling_off = read_reg_dword(
                r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
                "PowerThrottlingOff"
            )
                .map(|v| v == 1)
                .unwrap_or(false);

            let transparency_off = read_reg_dword(
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency"
            )
                .map(|v| v == 0)
                .unwrap_or(false);

            let defender_cap_on = read_reg_dword(
                r"HKLM\SOFTWARE\Microsoft\Windows Defender\Scan",
                "AvgCPULoadFactor"
            )
                .or_else(|| {
                    read_reg_dword(
                        r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender\Scan",
                        "AvgCPULoadFactor"
                    )
                })
                .map(|v| v <= 30)
                .unwrap_or(false);

            let fso_off = read_reg_dword(r"HKCU\System\GameConfigStore", "GameDVR_FSEBehavior")
                .map(|v| v == 2)
                .unwrap_or(false);

            let explorer_this_pc = read_reg_dword(
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "LaunchTo"
            )
                .map(|v| v == 1)
                .unwrap_or(false);

            let mouse_accel_off = read_reg_sz(r"HKCU\Control Panel\Mouse", "MouseSpeed")
                .as_deref()
                == Some("0");

            let high_power = get_power_plan() == "high";

            Ok(TweaksState {
                game_priority,
                low_latency,
                safe_services,
                disable_printing,
                disable_mpo,
                enable_hags,
                bg_apps_off,
                power_throttling_off,
                transparency_off,
                defender_cap_on,
                fso_off,
                explorer_this_pc,
                mouse_accel_off,
                high_power,
            })
        }).await
        .map_err(|e| e.to_string())?
}
