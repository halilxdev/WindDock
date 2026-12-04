//! Helpers to call blocking Windows APIs (WinRT, SetupAPI) from async Tauri commands
//! without freezing the interface.

use anyhow::Result;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

/// Runs `work` on a worker thread (COM initialised there) and returns its result in the
/// error type Tauri commands use.
pub async fn blocking<T, F>(work: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || {
        // SAFETY: initialises COM for this worker thread. The result is ignored on purpose:
        // it only says whether the thread was already initialised.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        work()
    })
    .await
    .map_err(|err| err.to_string())?
    .map_err(|err| format!("{err:#}"))
}
