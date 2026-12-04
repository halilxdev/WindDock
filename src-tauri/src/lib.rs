mod appbar;
mod audio;
mod bluetooth;
mod bars;
mod config;
mod fullscreen;
mod icons;
mod monitors;
mod network;
mod popup_guard;
mod popups;
mod radios;
mod shell;
mod window_tracker;
mod winrt;

use std::sync::Mutex;

use notify::RecommendedWatcher;
use tauri::{Manager, RunEvent, WindowEvent};

/// Keeps the config file watcher alive for the whole run.
struct ConfigWatcher(#[allow(dead_code)] Mutex<RecommendedWatcher>);

pub fn run() {
    tauri::Builder::default()
        .manage(bars::BarsState::default())
        .manage(window_tracker::WindowsState::default())
        .manage(popups::PopupState::default())
        .invoke_handler(tauri::generate_handler![
            bars::bar_context,
            bars::set_bar_width,
            bars::set_apps,
            bluetooth::bluetooth_state,
            bluetooth::set_bluetooth,
            network::network_state,
            network::wifi_scan,
            network::set_wifi,
            network::wifi_disconnect,
            network::wifi_connect,
            audio::get_volume,
            audio::set_volume,
            audio::set_muted,
            popups::popup_request,
            popups::toggle_popup,
            popups::hide_popup,
            window_tracker::close_window,
            shell::launch_app,
            shell::open_start_menu,
            shell::open_search,
            shell::open_target,
            window_tracker::list_windows,
            window_tracker::activate_window,
            icons::get_icon
        ])
        .on_window_event(|window, event| {
            if popups::is_popup(window.label()) {
                // Clicking elsewhere closes the popup.
                if let WindowEvent::Focused(false) = event {
                    let _ = popups::hide(window.app_handle());
                }
                return;
            }
            if !bars::is_bar(window.label()) {
                return;
            }
            match event {
                // Moving a bar to a monitor with another DPI: place it again.
                WindowEvent::ScaleFactorChanged { .. } => {
                    bars::schedule_reconcile(window.app_handle());
                }
                // Something else moved the bar (shell, display change): put it back.
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => bars::keep_in_place(window),
                _ => {}
            }
        })
        .setup(|app| {
            bars::reconcile(app.handle())?;
            popups::create(app.handle())?;
            fullscreen::start(app.handle());
            let handle = app.handle().clone();
            monitors::watch_display_changes(move || bars::schedule_reconcile(&handle))?;

            window_tracker::start(app.handle())?;

            // Hot reload: any change of config.json updates the bars, no restart needed.
            let handle = app.handle().clone();
            let watcher = config::Config::watch(app.handle(), move || bars::schedule_reconcile(&handle))?;
            app.manage(ConfigWatcher(Mutex::new(watcher)));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::ExitRequested { code, api, .. } = event {
                if code.is_none() {
                    // Last window closed (e.g. the only enabled monitor was unplugged):
                    // the bars come back with the next display change, keep running.
                    api.prevent_exit();
                } else {
                    bars::unregister_all(app);
                }
            }
        });
}
