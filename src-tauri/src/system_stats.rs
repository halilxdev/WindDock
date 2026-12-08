//! Processor and memory use, for the system widget: the figures of the Task Manager, read from
//! documented Win32 calls (no admin rights, nothing leaves the computer).

use std::sync::Mutex;

use serde::Serialize;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

const BYTES_PER_GB: f64 = 1024.0 * 1024.0 * 1024.0;

/// Mirrored by `SystemStats` in `src/types.ts`.
#[derive(Debug, PartialEq, Serialize)]
pub struct SystemStats {
    /// Share of processor time busy since the previous call, 0 to 100; None on the first one.
    pub processor: Option<f64>,
    /// Share of physical memory in use, 0 to 100.
    pub memory: u32,
    pub memory_used_gb: f64,
    pub memory_total_gb: f64,
}

/// Processor time since start-up, all cores together, in 100 ns ticks.
#[derive(Debug, Clone, Copy)]
struct Times {
    idle: u64,
    total: u64,
}

static LAST: Mutex<Option<Times>> = Mutex::new(None);

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

fn times() -> Option<Times> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: the three pointers are writable FILETIMEs.
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    // The kernel time includes the idle time.
    Some(Times {
        idle: ticks(idle),
        total: ticks(kernel) + ticks(user),
    })
}

/// Percentage of the processor time between two readings that was not idle.
fn busy(before: Times, now: Times) -> Option<f64> {
    let total = now
        .total
        .checked_sub(before.total)
        .filter(|&total| total > 0)?;
    let idle = now.idle.saturating_sub(before.idle).min(total);
    Some(100.0 * (total - idle) as f64 / total as f64)
}

/// None when Windows gives no memory status.
#[tauri::command]
pub fn system_stats() -> Option<SystemStats> {
    let now = times();
    let processor = LAST.lock().ok().and_then(|mut last| {
        let before = std::mem::replace(&mut *last, now);
        busy(before?, now?)
    });
    let mut memory = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `memory` is a writable MEMORYSTATUSEX whose length is set, as the call requires.
    unsafe { GlobalMemoryStatusEx(&mut memory) }.ok()?;
    let used = memory.ullTotalPhys.saturating_sub(memory.ullAvailPhys);
    Some(SystemStats {
        processor,
        memory: memory.dwMemoryLoad.min(100),
        memory_used_gb: used as f64 / BYTES_PER_GB,
        memory_total_gb: memory.ullTotalPhys as f64 / BYTES_PER_GB,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_processor_is_busy_for_what_was_not_idle() {
        let before = Times {
            idle: 1000,
            total: 4000,
        };
        let now = Times {
            idle: 1750,
            total: 5000,
        };
        assert_eq!(busy(before, now), Some(25.0));
        assert_eq!(busy(before, before), None);
        // A clock that went back gives nothing rather than nonsense.
        assert_eq!(busy(now, before), None);
    }

    #[test]
    fn windows_gives_memory_and_processor_figures() {
        let first = system_stats().expect("memory status");
        assert!(first.memory <= 100 && first.memory_total_gb > 0.5);
        assert!(first.memory_used_gb <= first.memory_total_gb);
        std::thread::sleep(std::time::Duration::from_millis(120));
        let second = system_stats().expect("memory status");
        let processor = second.processor.expect("a second reading");
        assert!((0.0..=100.0).contains(&processor));
    }
}
