//! The battery of the computer (laptops), for the dock: the Windows taskbar that showed it is
//! hidden.

use serde::Serialize;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

/// Mirrored by `BatteryState` in `src/types.ts`.
#[derive(Debug, PartialEq, Serialize)]
pub struct BatteryState {
    /// 0 to 100.
    pub percent: u8,
    /// On mains power: charging, or full.
    pub plugged: bool,
}

/// `BATTERY_FLAG_NO_BATTERY` and `BATTERY_FLAG_UNKNOWN` of `winbase.h`.
const NO_BATTERY: u8 = 128;
const UNKNOWN: u8 = 255;

/// None without a battery, or when Windows does not know its level (255).
fn read(status: &SYSTEM_POWER_STATUS) -> Option<BatteryState> {
    if status.BatteryFlag == UNKNOWN
        || status.BatteryFlag & NO_BATTERY != 0
        || status.BatteryLifePercent > 100
    {
        return None;
    }
    Some(BatteryState {
        percent: status.BatteryLifePercent,
        plugged: status.ACLineStatus == 1,
    })
}

/// None on a computer without a battery.
#[tauri::command]
pub fn battery_state() -> Option<BatteryState> {
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` is a writable SYSTEM_POWER_STATUS.
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    read(&status)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(line: u8, flag: u8, percent: u8) -> SYSTEM_POWER_STATUS {
        SYSTEM_POWER_STATUS {
            ACLineStatus: line,
            BatteryFlag: flag,
            BatteryLifePercent: percent,
            ..Default::default()
        }
    }

    #[test]
    fn a_laptop_reports_level_and_mains() {
        let on_battery = BatteryState {
            percent: 64,
            plugged: false,
        };
        assert_eq!(read(&status(0, 0, 64)), Some(on_battery));
        assert!(read(&status(1, 8, 100)).is_some_and(|state| state.plugged));
    }

    #[test]
    fn no_battery_or_unknown_level_shows_nothing() {
        assert_eq!(read(&status(1, 128, 255)), None);
        assert_eq!(read(&status(1, 255, 255)), None);
        assert_eq!(read(&status(0, 0, 255)), None);
    }
}
