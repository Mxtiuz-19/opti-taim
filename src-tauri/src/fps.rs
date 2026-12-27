use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Default)]
struct FpsState {
    child: Option<Child>,
    current_fps: Option<u32>,
    last_update: Option<Instant>,
}

fn state() -> &'static Mutex<FpsState> {
    static STATE: OnceLock<Mutex<FpsState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(FpsState::default()))
}

const IGNORED_APPS: &[&str] = &[
    "dwm.exe",
    "explorer.exe",
    "pc-optimizer.exe",
    "opti taim.exe",
    "msedgewebview2.exe",
    "applicationframehost.exe",
    "searchhost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
];

fn find_presentmon() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            // Ruta real instalada por NSIS cuando bundle.resources tiene "bin/PresentMon.exe"
            let bundled_bin = dir.join("bin").join("PresentMon.exe");
            if bundled_bin.exists() {
                return Some(bundled_bin);
            }
            let bundled_root = dir.join("PresentMon.exe");
            if bundled_root.exists() {
                return Some(bundled_root);
            }
            let dev = dir.join("..").join("..").join("bin").join("PresentMon.exe");
            if dev.exists() {
                return Some(dev);
            }
        }
    }
    let cwd = PathBuf::from("bin").join("PresentMon.exe");
    if cwd.exists() {
        return Some(cwd);
    }
    let cwd_tauri = PathBuf::from("src-tauri")
        .join("bin")
        .join("PresentMon.exe");
    if cwd_tauri.exists() {
        return Some(cwd_tauri);
    }
    None
}

pub fn start_fps_monitor() {
    let mut st = match state().lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    if st.child.is_some() {
        return;
    }

    let Some(pm_path) = find_presentmon() else {
        return;
    };

    let mut cmd = Command::new(pm_path);
    cmd.args([
        "--session_name",
        "PCOptimizerHUD",
        "--stop_existing_session",
        "--output_stdout",
        "--no_console_stats",
        "--v1_metrics",
        "--exclude_dropped",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);

    let Ok(mut child) = cmd.spawn() else {
        return;
    };

    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        return;
    };

    st.child = Some(child);
    drop(st);

    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        let mut app_col: Option<usize> = None;
        let mut ms_col: Option<usize> = None;
        let mut buckets: HashMap<String, Vec<f64>> = HashMap::new();
        let mut window_start = Instant::now();

        for line in reader.lines().map_while(Result::ok) {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            if ms_col.is_none() {
                let headers: Vec<&str> = line.split(',').collect();
                app_col = headers
                    .iter()
                    .position(|h| h.trim().eq_ignore_ascii_case("Application"));
                ms_col = headers
                    .iter()
                    .position(|h| h.trim().eq_ignore_ascii_case("MsBetweenPresents"));
                continue;
            }

            if let (Some(a_idx), Some(m_idx)) = (app_col, ms_col) {
                let cols: Vec<&str> = line.split(',').collect();
                if let (Some(app_raw), Some(ms_raw)) = (cols.get(a_idx), cols.get(m_idx)) {
                    let app = app_raw.trim().to_lowercase();
                    if !IGNORED_APPS.contains(&app.as_str()) {
                        if let Ok(ms) = ms_raw.trim().parse::<f64>() {
                            if ms > 0.5 && ms < 500.0 {
                                buckets.entry(app).or_default().push(ms);
                            }
                        }
                    }
                }
            }

            if window_start.elapsed() >= Duration::from_millis(50) {
                if let Some((_name, samples)) = buckets.iter().max_by_key(|(_k, v)| v.len()) {
                    if samples.len() >= 2 {
                        let avg_ms: f64 = samples.iter().sum::<f64>() / samples.len() as f64;
                        let fps = (1000.0 / avg_ms).round() as u32;
                        if let Ok(mut st) = state().lock() {
                            st.current_fps = Some(fps);
                            st.last_update = Some(Instant::now());
                        }
                    }
                }
                buckets.clear();
                window_start = Instant::now();
            }
        }

        if let Ok(mut st) = state().lock() {
            st.child = None;
            st.current_fps = None;
        }
    });
}

pub fn stop_fps_monitor() {
    if let Ok(mut st) = state().lock() {
        if let Some(mut child) = st.child.take() {
            let _ = child.kill();
        }
        st.current_fps = None;
        st.last_update = None;
    }
}

pub fn get_current_fps() -> Option<u32> {
    let st = state().lock().ok()?;
    let last = st.last_update?;
    if last.elapsed() > Duration::from_secs(2) {
        None
    } else {
        st.current_fps
    }
}

#[tauri::command]
pub fn get_fast_fps() -> Option<u32> {
    get_current_fps()
}
