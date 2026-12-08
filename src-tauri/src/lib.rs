mod appbar;
mod attention;
mod audio;
mod autohide;
mod autostart;
mod backdrop;
mod bars;
mod bluetooth;
mod bug_report;
mod config;
mod config_issues;
mod dock_target;
mod file_dialog;
mod fullscreen;
mod glass;
mod hang_guard;
mod hover_preview;
mod icons;
mod keyhook;
mod lifecycle;
mod media;
mod monitors;
mod native_taskbar;
mod network;
mod popup_guard;
mod popups;
mod power;
mod radios;
mod settings;
mod shell;
mod shots;
mod sidebar;
mod start_menu;
mod system_stats;
mod tabs;
mod theme;
mod updates;
mod usage;
mod wallpaper;
mod wallpaper_gallery;
mod welcome;
mod widgets;
mod window_tracker;
mod winrt;

use std::sync::Mutex;

use notify::RecommendedWatcher;
use tauri::{Manager, RunEvent, WindowEvent};

/// Keeps the config file watcher alive for the whole run.
struct ConfigWatcher(#[allow(dead_code)] Mutex<RecommendedWatcher>);

pub fn run() {
    // Started as the taskbar watchdog (see `native_taskbar.rs`): no app, just wait and restore.
    if native_taskbar::run_if_watchdog() {
        return;
    }
    // Started by the installer or uninstaller: quit the running app, no app of our own.
    if lifecycle::run_if_quit() {
        return;
    }
    // Started by the uninstaller: give back the wallpaper WindDock had changed, if any.
    if wallpaper_gallery::run_if_restore() {
        return;
    }
    // Started as the Windows key helper (see `keyhook.rs`): only the keyboard hook.
    if keyhook::run_if_helper() {
        return;
    }
    // Already running (launched again from the Start menu): the running app shows its
    // settings, this copy stops here.
    if lifecycle::run_if_second_instance() {
        log_info!("launched again: the running WindDock shows its settings");
        return;
    }
    log_info!("WindDock {} started", env!("CARGO_PKG_VERSION"));
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(bars::BarsState::default())
        .manage(widgets::WidgetsState::default())
        .manage(sidebar::SidebarState::default())
        .manage(window_tracker::WindowsState::default())
        .manage(popups::PopupState::default())
        .manage(usage::UsageState::default())
        .manage(hover_preview::HoverState::default())
        .invoke_handler(tauri::generate_handler![
            bars::bar_context,
            bars::set_bar_width,
            bars::set_apps,
            bars::start_dock_drag,
            widgets::widget_context,
            widgets::set_widget_width,
            widgets::start_widget_drag,
            widgets::get_widgets,
            widgets::save_widgets,
            widgets::save_weather_place,
            widgets::save_sidebar,
            sidebar::sidebar_context,
            sidebar::set_sidebar_height,
            system_stats::system_stats,
            system_stats::system_drives,
            wallpaper::wallpaper,
            wallpaper_gallery::wallpaper_gallery,
            wallpaper_gallery::apply_wallpaper,
            wallpaper_gallery::restore_wallpapers,
            wallpaper_gallery::import_wallpaper,
            wallpaper_gallery::custom_wallpaper,
            wallpaper_gallery::stale_wallpapers,
            bluetooth::bluetooth_state,
            bluetooth::set_bluetooth,
            network::network_link,
            network::network_state,
            network::wifi_scan,
            network::set_wifi,
            network::wifi_disconnect,
            network::wifi_connect,
            start_menu::list_start_apps,
            usage::frequent_apps,
            media::media_state,
            media::media_control,
            tabs::window_tabs,
            start_menu::power_action,
            start_menu::open_config_folder,
            start_menu::quit_app,
            popups::open_start,
            popups::open_search,
            popups::popup_switch,
            audio::get_volume,
            audio::set_volume,
            audio::set_muted,
            power::battery_state,
            popups::popup_request,
            theme::ui_settings,
            theme::import_theme,
            theme::export_theme,
            theme::theme_variables,
            theme::create_theme,
            theme::save_theme,
            theme::delete_theme,
            settings::get_settings,
            settings::save_settings,
            settings::open_settings,
            welcome::open_welcome,
            welcome::close_welcome,
            theme::choose_theme,
            lifecycle::lifecycle_state,
            lifecycle::set_start_with_windows,
            lifecycle::start_uninstall,
            config_issues::config_issues,
            updates::update_status,
            updates::check_for_update,
            updates::install_update,
            popups::toggle_popup,
            popups::hide_popup,
            shots::capture_window,
            hover_preview::hover_request,
            hover_preview::show_hover_preview,
            hover_preview::hide_hover_preview,
            window_tracker::close_window,
            shell::launch_app,
            shell::open_task_manager,
            keyhook::open_notification_center,
            shell::open_target,
            bug_report::bug_report_info,
            window_tracker::list_windows,
            window_tracker::activate_window,
            icons::get_icon,
            glass::set_glass
        ])
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Destroyed) {
                glass::forget(window.label());
            }
            if popups::is_popup(window.label()) {
                // Clicking elsewhere closes the popup.
                if let WindowEvent::Focused(false) = event {
                    let _ = popups::hide(window.app_handle());
                }
                return;
            }
            if sidebar::is_sidebar(window.label()) {
                match event {
                    WindowEvent::ScaleFactorChanged { .. } => {
                        bars::schedule_reconcile(window.app_handle());
                    }
                    WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                        sidebar::keep_in_place(window);
                    }
                    _ => {}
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
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                    bars::keep_in_place(window);
                    widgets::dock_moved(window.app_handle(), window.label());
                }
                _ => {}
            }
        })
        .setup(|app| {
            appbar::wait_for_shell(std::time::Duration::from_secs(60));
            native_taskbar::start(app.handle());
            native_taskbar::apply(app.handle());
            glass::watch(app.handle());
            lifecycle::listen_for_quit(app.handle());
            lifecycle::listen_for_second_launch(app.handle());
            autostart::apply(app.handle());
            theme::load_look(app.handle());
            bars::reconcile(app.handle())?;
            popups::create(app.handle())?;
            dock_target::create(app.handle())?;
            hover_preview::create(app.handle())?;
            fullscreen::start(app.handle());
            autohide::start(app.handle());
            keyhook::start(app.handle());
            updates::start(app.handle());
            // A window created hidden can keep the keyboard at start-up: give it back.
            std::thread::spawn(|| {
                for _ in 0..5 {
                    std::thread::sleep(std::time::Duration::from_millis(600));
                    appbar::release_hidden_foreground(window_tracker::foreground_app());
                }
            });
            let handle = app.handle().clone();
            monitors::watch_display_changes(move || bars::schedule_reconcile(&handle))?;

            window_tracker::start(app.handle())?;
            hang_guard::start(app.handle());
            // Before the watcher, so that remembering it was shown reloads nothing.
            welcome::show_first_time(app.handle());

            // Hot reload: any change of config.json updates the bars, no restart needed.
            let handle = app.handle().clone();
            let watcher = config::Config::watch(app.handle(), move || {
                native_taskbar::apply(&handle);
                autostart::apply(&handle);
                theme::broadcast(&handle);
                bars::schedule_reconcile(&handle);
            })?;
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
                    log_info!("WindDock quitting (code {code:?})");
                    native_taskbar::restore();
                    bars::unregister_all(app);
                }
            }
        });
}
