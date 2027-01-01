use serde::Serialize;
use std::collections::HashSet;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use sysinfo::{ProcessesToUpdate, System};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const POWER_BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const POWER_HIGH_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

pub const KNOWN_GAMES: &[(&str, &str)] = &[
    ("fortniteclient-win64-shipping.exe", "Fortnite"),
    ("valorant-win64-shipping.exe", "Valorant"),
    ("cs2.exe", "CS2"),
    ("bloodstrike.exe", "Blood Strike"),
    ("robloxplayerbeta.exe", "Roblox"),
    ("r5apex.exe", "Apex Legends"),
    ("gta5.exe", "GTA V"),
    ("league of legends.exe", "League of Legends"),
    ("overwatch.exe", "Overwatch 2"),
    ("cod.exe", "Call of Duty"),
];

const HEAVY_BG_APPS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "firefox.exe",
    "opera.exe",
    "discord.exe",
    "spotify.exe",
];

#[derive(Default)]
struct BoostState {
    boosted_game_pids: HashSet<u32>,
    lowered_bg_pids: HashSet<u32>,
    last_game_name: Option<String>,
    switched_power: bool,
}

fn state() -> &'static Mutex<BoostState> {
    static STATE: OnceLock<Mutex<BoostState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(BoostState::default()))
}

#[derive(Debug, Clone, Serialize)]
pub struct GameBoostStatus {
    pub active_game: Option<String>,
    pub game_pids: usize,
    pub lowered_bg: usize,
    pub restored: usize,
    pub message: String,
}

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn set_power_guid(guid: &str) {
    let _ = hidden_cmd("powercfg").args(["/setactive", guid]).output();
}

static GB_SYS: OnceLock<Mutex<Option<System>>> = OnceLock::new();

fn list_processes_fast() -> Vec<(String, u32)> {
    let mutex = GB_SYS.get_or_init(|| Mutex::new(System::new().ok()));
    let Ok(mut guard) = mutex.lock() else {
        return Vec::new();
    };
    let Some(sys) = guard.as_mut() else {
        return Vec::new();
    };

    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.processes()
        .iter()
        .map(|(pid, p)| (p.name().to_string_lossy().to_lowercase(), pid.as_u32()))
        .filter(|(name, pid)| !name.is_empty() && *pid > 0)
        .collect()
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit_handle: i32, process_id: u32) -> *mut core::ffi::c_void;
    fn SetPriorityClass(process: *mut core::ffi::c_void, priority_class: u32) -> i32;
    fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
}

fn set_priorities_hidden(pids: &[u32], priority: &str) {
    #[cfg(target_os = "windows")]
    {
        const PROCESS_SET_INFORMATION: u32 = 0x0200;
        const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
        let class = match priority {
            "Idle" => 0x00000040,
            "BelowNormal" => 0x00004000,
            "Normal" => 0x00000020,
            "AboveNormal" => 0x00008000,
            "High" => 0x00000080,
            _ => return,
        };

        for &pid in pids {
            if pid == 0 {
                continue;
            }
            unsafe {
                let handle = OpenProcess(
                    PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
                    0,
                    pid,
                );
                if !handle.is_null() {
                    let _ = SetPriorityClass(handle, class);
                    let _ = CloseHandle(handle);
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (pids, priority);
    }
}

fn check_impl(
    eco_bg: bool,
    extra_games: Vec<String>,
    auto_power: bool,
) -> Result<GameBoostStatus, String> {
    let procs = list_processes_fast();
    let custom_set: HashSet<String> = extra_games
        .into_iter()
        .map(|g| g.trim().to_lowercase())
        .filter(|g| !g.is_empty())
        .collect();

    let mut found_game_name: Option<String> = None;
    let mut found_game_pids: HashSet<u32> = HashSet::new();
    let mut bg_pids: HashSet<u32> = HashSet::new();

    for (name, pid) in &procs {
        if let Some((_, display)) = KNOWN_GAMES.iter().find(|(exe, _)| *exe == name.as_str()) {
            if found_game_name.is_none() {
                found_game_name = Some((*display).to_string());
            }
            found_game_pids.insert(*pid);
        } else if custom_set.contains(name) {
            if found_game_name.is_none() {
                found_game_name = Some(name.clone());
            }
            found_game_pids.insert(*pid);
        } else if HEAVY_BG_APPS.contains(&name.as_str()) {
            bg_pids.insert(*pid);
        }
    }

    let mut st = state().lock().map_err(|e| e.to_string())?;

    if let Some(game_name) = found_game_name {
        if auto_power && !st.switched_power {
            set_power_guid(POWER_HIGH_GUID);
            st.switched_power = true;
        }

        let to_boost: Vec<u32> = found_game_pids
            .iter()
            .copied()
            .filter(|pid| !st.boosted_game_pids.contains(pid))
            .collect();
        if !to_boost.is_empty() {
            set_priorities_hidden(&to_boost, "High");
            for pid in to_boost {
                st.boosted_game_pids.insert(pid);
            }
        }

        let mut restored = 0usize;
        if eco_bg {
            let to_lower: Vec<u32> = bg_pids
                .iter()
                .copied()
                .filter(|pid| !st.lowered_bg_pids.contains(pid))
                .collect();
            if !to_lower.is_empty() {
                set_priorities_hidden(&to_lower, "Idle");
                for pid in to_lower {
                    st.lowered_bg_pids.insert(pid);
                }
            }
        } else if !st.lowered_bg_pids.is_empty() {
            let to_restore: Vec<u32> = st.lowered_bg_pids.drain().collect();
            restored = to_restore.len();
            set_priorities_hidden(&to_restore, "Normal");
        }

        st.last_game_name = Some(game_name.clone());
        let bg_count = st.lowered_bg_pids.len();
        let game_count = found_game_pids.len();
        let message = if eco_bg && bg_count > 0 {
            format!(
                "Juego activo: {} (prioridad Alta) - {} apps en Eficiencia.",
                game_name, bg_count
            )
        } else {
            format!("Juego activo: {} (prioridad Alta).", game_name)
        };

        Ok(GameBoostStatus {
            active_game: Some(game_name),
            game_pids: game_count,
            lowered_bg: bg_count,
            restored,
            message,
        })
    } else {
        let mut to_restore: Vec<u32> = Vec::new();
        to_restore.extend(st.boosted_game_pids.drain());
        to_restore.extend(st.lowered_bg_pids.drain());
        let restored = to_restore.len();

        let prev_game = st.last_game_name.take();
        let restore_power = st.switched_power;
        st.switched_power = false;
        drop(st);

        if !to_restore.is_empty() {
            set_priorities_hidden(&to_restore, "Normal");
        }
        if restore_power {
            set_power_guid(POWER_BALANCED_GUID);
        }

        let message = if let Some(prev) = prev_game {
            format!(
                "{} se cerró. Prioridades restauradas a Normal ({} procesos).",
                prev, restored
            )
        } else {
            "Vigilando juegos cada 6s... Ninguno abierto.".to_string()
        };

        Ok(GameBoostStatus {
            active_game: None,
            game_pids: 0,
            lowered_bg: 0,
            restored,
            message,
        })
    }
}

fn restore_impl() -> Result<String, String> {
    let mut st = state().lock().map_err(|e| e.to_string())?;
    let mut to_restore: Vec<u32> = Vec::new();
    to_restore.extend(st.boosted_game_pids.drain());
    to_restore.extend(st.lowered_bg_pids.drain());
    st.last_game_name = None;
    let restore_power = st.switched_power;
    st.switched_power = false;
    drop(st);

    if restore_power {
        set_power_guid(POWER_BALANCED_GUID);
    }

    if to_restore.is_empty() && !restore_power {
        return Ok("Todo ya estaba en prioridad Normal.".to_string());
    }

    let count = to_restore.len();
    set_priorities_hidden(&to_restore, "Normal");
    Ok(format!(
        "Prioridades restauradas a Normal ({} procesos).",
        count
    ))
}

#[tauri::command]
pub async fn check_game_boost(
    eco_bg: bool,
    extra_games: Vec<String>,
    auto_power: Option<bool>,
) -> Result<GameBoostStatus, String> {
    let use_auto_power = auto_power.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || check_impl(eco_bg, extra_games, use_auto_power))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn restore_game_boost() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(restore_impl)
        .await
        .map_err(|e| e.to_string())?
}
