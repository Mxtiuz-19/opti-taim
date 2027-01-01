mod app_settings;
mod cleaner;
mod fps;
mod game_boost;
mod monitor;
mod network;
mod overlay;
mod advanced;
mod startup;
mod system_tweaks;

use monitor::AppState;
use std::collections::HashMap;
use std::sync::Mutex;
use sysinfo::{ Disks, System };
use tauri::Manager;
use tauri::menu::{ Menu, MenuItem };
use tauri::tray::{ MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent };

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut sys = System::new_all().expect("No se pudo inicializar System");
    sys.refresh_all();
    let disks = Disks::new_with_refreshed_list().expect("No se pudo inicializar Disks");

    tauri::Builder
        ::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState {
            sys: Mutex::new(sys),
            disks: Mutex::new(disks),
            icon_cache: Mutex::new(HashMap::new()),
        })
        .setup(|app| {
            let open_i = MenuItem::with_id(app, "open", "Abrir PC Optimizer", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_i, &quit_i])?;

            let mut builder = TrayIconBuilder::new()
                .tooltip("PC Optimizer")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "open" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.unminimize();
                                let _ = window.set_focus();
                            }
                        }
                        "quit" => {
                            fps::stop_fps_monitor();
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if
                        let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.unminimize();
                            let _ = window.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                builder = builder.icon(icon);
            }

            let _tray = builder.build(app)?;

            if std::env::args().any(|a| a == "--minimized") {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(
            tauri::generate_handler![
                monitor::get_system_stats,
                monitor::get_processes,
                monitor::get_process_icon,
                monitor::set_process_priority,
                cleaner::scan_system,
                cleaner::run_quick_fix,
                cleaner::clean_browser_cache,
                cleaner::scan_deep_cleanup,
                cleaner::run_deep_cleanup,
                cleaner::scan_extra_cleanup,
                cleaner::run_extra_cleanup,
                advanced::get_fps_diagnostics,
                advanced::open_core_isolation_settings,
                advanced::get_memory_breakdown,
                advanced::purge_standby_list,
                advanced::get_cpu_tuning_state,
                advanced::apply_cpu_tuning,
                advanced::restore_cpu_tuning,
                advanced::get_fast_startup_enabled,
                advanced::set_fast_startup_enabled,
                advanced::run_windows_repair,
                advanced::get_timer_resolution_state,
                advanced::set_timer_resolution,
                advanced::test_network_stability,
                advanced::get_pcie_aspm_off,
                advanced::set_pcie_aspm_off,
                advanced::run_ssd_retrim,
                system_tweaks::apply_input_lag_tweaks,
                system_tweaks::apply_mpo_hags,
                system_tweaks::restore_input_lag_defaults,
                system_tweaks::apply_svchost_tweak,
                system_tweaks::restore_svchost_default,
                system_tweaks::apply_privacy_tweaks,
                system_tweaks::restore_privacy_defaults,
                system_tweaks::apply_network_tweaks,
                system_tweaks::restore_network_defaults,
                system_tweaks::enable_fast_response,
                system_tweaks::apply_tournament_tweaks,
                system_tweaks::restore_tournament_defaults,
                system_tweaks::apply_gpu_tweak,
                system_tweaks::enable_extreme_performance,
                system_tweaks::enable_ultimate_performance,
                system_tweaks::set_hibernation,
                system_tweaks::set_visual_effects,
                system_tweaks::get_power_plan,
                system_tweaks::set_power_plan,
                system_tweaks::create_restore_point,
                system_tweaks::restart_pc,
                system_tweaks::cancel_restart,
                system_tweaks::apply_extra_gaming_tweaks,
                system_tweaks::restore_extra_gaming_tweaks,
                system_tweaks::get_tweaks_state,
                system_tweaks::optimize_lan_network,
                system_tweaks::optimize_wifi_network,
                startup::get_startup_items,
                startup::set_startup_enabled,
                network::test_dns_pings,
                network::set_dns_provider,
                game_boost::check_game_boost,
                game_boost::restore_game_boost,
                overlay::toggle_overlay,
                overlay::get_overlay_stats,
                overlay::quick_ram_boost,
                fps::get_fast_fps,
                overlay::get_fast_ping,
                overlay::apply_hud_layout,
                app_settings::pick_exe_file,
                app_settings::get_run_on_startup,
                app_settings::set_run_on_startup,
                app_settings::quit_app,
                app_settings::check_update_available,
                app_settings::install_available_update
            ]
        )
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                fps::stop_fps_monitor();
            }
        });
}
