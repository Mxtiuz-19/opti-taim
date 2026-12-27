use serde::Serialize;
use std::collections::HashSet;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const POWER_BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const POWER_HIGH_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

const KNOWN_GAMES: &[(&str, &str)] = &[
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

fn list_processes_fast() -> Vec<(String, u32)> {
    let Ok(out) = hidden_cmd("tasklist").args(["/FO", "CSV", "/NH"]).output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut result = Vec::new();

    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('"') {
            continue;
        }
        let mut parts = line.split("\",\"");
        let name = parts
            .next()
            .unwrap_or("")
            .trim_start_matches('"')
            .to_lowercase();
        let pid_str = parts.next().unwrap_or("").trim_end_matches('"');
        if let Ok(pid) = pid_str.parse::<u32>() {
            if !name.is_empty() && pid > 0 {
                result.push((name, pid));
            }
        }
    }
    result
}

fn set_priorities_hidden(pids: &[u32], priority: &str) {
    if pids.is_empty() {
        return;
    }
    let pid_list = pids
        .iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "foreach ($id in @({})) {{ try {{ $p = Get-Process -Id $id -ErrorAction Stop; if ($p.PriorityClass -ne '{}') {{ $p.PriorityClass = '{}' }} }} catch {{}} }}",
        pid_list, priority, priority
    );
    let _ = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .output();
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
