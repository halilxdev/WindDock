//! Hang guard: if the main thread (the one that runs every window) stops answering, the user
//! must not be left without a taskbar (rule n° 1 of `AGENTS.md`). The watchdog process only
//! acts when the app dies; a hung app is still alive.
//!
//! A thread posts a tiny task to the main thread every second and checks when the last one
//! ran. Past `HANG_LIMIT` without an answer, it shows the native taskbar again and writes the
//! event to the log file; when the main thread answers again, the taskbar setting of
//! `config.json` is applied again.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use tauri::AppHandle;

use crate::native_taskbar;

/// How long the main thread may stay silent before it is considered hung.
const HANG_LIMIT: Duration = Duration::from_secs(10);
/// How often the main thread is asked for a sign of life.
const BEAT: Duration = Duration::from_secs(1);

/// Milliseconds since `start` when the main thread last answered (0: not yet).
static LAST_ANSWER: AtomicU64 = AtomicU64::new(0);

/// Starts the guard. Checks only begin once the main thread has answered once, so a slow
/// start-up (waiting for Explorer) is not taken for a hang.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    let origin = Instant::now();
    std::thread::spawn(move || {
        let mut hung = false;
        loop {
            let _ = app.run_on_main_thread(move || {
                let now = origin.elapsed().as_millis() as u64;
                LAST_ANSWER.store(now.max(1), Ordering::SeqCst);
            });
            std::thread::sleep(BEAT);
            let last = LAST_ANSWER.load(Ordering::SeqCst);
            if last == 0 {
                continue;
            }
            let silent = origin.elapsed().saturating_sub(Duration::from_millis(last));
            if !hung && silent > HANG_LIMIT {
                hung = true;
                crate::log_error!(
                    "main thread not answering for {} s: native taskbar shown",
                    silent.as_secs()
                );
                native_taskbar::restore();
            } else if hung && silent <= BEAT * 2 {
                hung = false;
                crate::log_info!("main thread answering again");
                native_taskbar::apply(&app);
            }
        }
    });
}
