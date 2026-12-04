mod appbar;
mod backdrop;
mod bars;
mod config;
mod monitors;

use tauri::{Manager, RunEvent, WindowEvent};

pub fn run() {
    tauri::Builder::default()
        .manage(bars::BarsState::default())
        .invoke_handler(tauri::generate_handler![bars::bar_context])
        .on_window_event(|window, event| {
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
            let handle = app.handle().clone();
            monitors::watch_display_changes(move || bars::schedule_reconcile(&handle))?;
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
