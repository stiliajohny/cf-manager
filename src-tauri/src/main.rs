// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod cloudflare;
mod keychain;
mod tunnel;
mod utils;

use tauri::Manager;
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::menu::{Menu, MenuItem};
use tauri::Emitter;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Create tray menu items
            let show_item = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "Hide", true, None::<&str>)?;
            let start_all_item = MenuItem::with_id(app, "start_all", "Start All Tunnels", true, None::<&str>)?;
            let stop_all_item = MenuItem::with_id(app, "stop_all", "Stop All Tunnels", true, None::<&str>)?;
            let dashboard_item = MenuItem::with_id(app, "dashboard", "Open Dashboard", true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[
                &show_item,
                &hide_item,
                &start_all_item,
                &stop_all_item,
                &dashboard_item,
                &settings_item,
                &quit_item,
            ])?;

            // Create tray icon
            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| {
                    if let Some(window) = app.get_webview_window("main") {
                        match event.id.as_ref() {
                            "show" => {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                            "hide" => {
                                let _ = window.hide();
                            }
                            "start_all" => {
                                let _ = window.show();
                                let _ = window.set_focus();
                                let _ = window.emit("tray-action", "start-all");
                            }
                            "stop_all" => {
                                let _ = window.show();
                                let _ = window.set_focus();
                                let _ = window.emit("tray-action", "stop-all");
                            }
                            "dashboard" => {
                                let _ = window.show();
                                let _ = window.set_focus();
                                let _ = window.emit("tray-action", "dashboard");
                            }
                            "settings" => {
                                let _ = window.show();
                                let _ = window.set_focus();
                                let _ = window.emit("tray-action", "settings");
                            }
                            "quit" => {
                                app.exit(0);
                            }
                            _ => {}
                        }
                    } else {
                        if event.id.as_ref() == "quit" {
                            app.exit(0);
                        }
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: _,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::authenticate,
            commands::get_accounts,
            commands::get_zones,
            commands::get_tunnels,
            commands::create_tunnel,
            commands::start_tunnel_command,
            commands::stop_tunnel_command,
            commands::delete_tunnel_command,
            commands::check_cloudflared_command,
            commands::save_credentials_command,
            commands::load_credentials_command,
            commands::delete_credentials_command,
            commands::get_tunnel_metrics,
            commands::get_zone_metrics,
            commands::set_tunnel_token,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

