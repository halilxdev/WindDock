//! Bluetooth: radio state, paired devices, their connection state and battery level.
//!
//! Devices and batteries come from the Windows device tree (SetupAPI): classic devices and
//! Low Energy devices expose a "connected" flag and, when they report it, a battery level
//! (property `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2`, on the device or on one of its
//! services). Nodes of one physical device share a container id.

use std::collections::HashMap;

use anyhow::Result;
use serde::Serialize;
use tauri::AppHandle;
use windows::Devices::Radios::RadioKind;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInfo, SetupDiGetClassDevsW, SetupDiGetDeviceInstanceIdW,
    SetupDiGetDevicePropertyW,
};
use windows::Win32::Devices::Properties::DEVPROPTYPE;
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::{GUID, PCWSTR, w};

use crate::{radios, winrt};

/// Mirrored by `BluetoothDevice` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct BluetoothDevice {
    pub name: String,
    pub connected: bool,
    /// 0 to 100, when the device reports it.
    pub battery: Option<u8>,
    /// `keyboard`, `mouse`, `headphones`, `gamepad`, `phone` or `other`.
    pub kind: &'static str,
}

/// Mirrored by `BluetoothState` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct BluetoothState {
    /// `None`: this computer has no Bluetooth radio.
    pub on: Option<bool>,
    pub devices: Vec<BluetoothDevice>,
}

const fn key(fmtid: u128, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY {
        fmtid: GUID::from_u128(fmtid),
        pid,
    }
}

const FRIENDLY_NAME: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14);
const CONTAINER_ID: DEVPROPKEY = key(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c, 2);
const IS_CONNECTED: DEVPROPKEY = key(0x83da6326_97a6_4088_9453_a1923f573b29, 15);
/// Bluetooth "class of device" (classic devices only): a 24-bit number.
const CLASS_OF_DEVICE: DEVPROPKEY = key(0x2bd67d8b_8beb_48d5_87e0_6cda3428040a, 4);
const BATTERY: DEVPROPKEY = key(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5, 2);

/// Raw bytes of a device property, if the device has it.
fn property(set: HDEVINFO, data: &SP_DEVINFO_DATA, wanted: &DEVPROPKEY) -> Option<Vec<u8>> {
    let mut kind = DEVPROPTYPE(0);
    let mut buffer = vec![0u8; 512];
    let mut size = 0u32;
    // SAFETY: `set` and `data` come from the enumeration below; the out-pointers and the
    // buffer are valid for the call.
    unsafe {
        SetupDiGetDevicePropertyW(
            set,
            data,
            wanted,
            &mut kind,
            Some(&mut buffer),
            Some(&mut size),
            0,
        )
        .ok()?;
    }
    buffer.truncate(size as usize);
    Some(buffer)
}

fn text(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    String::from_utf16_lossy(&units)
        .trim_end_matches('\0')
        .to_string()
}

fn instance_id(set: HDEVINFO, data: &SP_DEVINFO_DATA) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: `buffer` is valid for the call; `set` and `data` come from the enumeration.
    let ok = unsafe { SetupDiGetDeviceInstanceIdW(set, data, Some(&mut buffer), None).is_ok() };
    if ok {
        let len = buffer
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..len])
    } else {
        String::new()
    }
}

#[derive(Default)]
struct Gathered {
    name: Option<String>,
    connected: bool,
    battery: Option<u8>,
    class: Option<u32>,
}

/// Walks the devices of one enumerator (`BTHENUM`: classic, `BTHLE`: Low Energy).
fn gather(enumerator: PCWSTR, found: &mut HashMap<Vec<u8>, Gathered>) {
    // SAFETY: SetupAPI enumeration; the device list is destroyed before returning and
    // `data` is initialised with its size as the API requires.
    unsafe {
        let Ok(set) =
            SetupDiGetClassDevsW(None, enumerator, None, DIGCF_ALLCLASSES | DIGCF_PRESENT)
        else {
            return;
        };
        let mut index = 0;
        loop {
            let mut data = SP_DEVINFO_DATA {
                cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            if SetupDiEnumDeviceInfo(set, index, &mut data).is_err() {
                break;
            }
            index += 1;
            let Some(container) = property(set, &data, &CONTAINER_ID) else {
                continue;
            };
            let entry = found.entry(container).or_default();
            if let Some(level) =
                property(set, &data, &BATTERY).and_then(|bytes| bytes.first().copied())
            {
                entry.battery = Some(level.min(100));
            }
            // The node of the device itself (not one of its services) has the name and the
            // connection state.
            let id = instance_id(set, &data).to_uppercase();
            if id.starts_with("BTHENUM\\DEV_") || id.starts_with("BTHLE\\DEV_") {
                entry.name = property(set, &data, &FRIENDLY_NAME).map(|bytes| text(&bytes));
                entry.class = property(set, &data, &CLASS_OF_DEVICE)
                    .and_then(|bytes| bytes.first_chunk::<4>().map(|raw| u32::from_le_bytes(*raw)));
                entry.connected = property(set, &data, &IS_CONNECTED)
                    .is_some_and(|bytes| bytes.first() == Some(&0xFF) || bytes.first() == Some(&1));
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
    }
}

/// What the device is: from its class of device when it has one (classic devices), otherwise
/// from its name (Low Energy devices have no class).
fn kind_of(class: Option<u32>, name: &str) -> &'static str {
    if let Some(class) = class {
        let major = (class >> 8) & 0x1F;
        let minor = (class >> 2) & 0x3F;
        match major {
            2 => return "phone",
            4 => return "headphones",
            // Peripheral: bits 4-5 of the minor class tell keyboard / pointing device.
            5 => match (minor >> 4) & 0x3 {
                1 | 3 => return "keyboard",
                2 => return "mouse",
                _ => {
                    if matches!(minor & 0xF, 1 | 2) {
                        return "gamepad";
                    }
                }
            },
            _ => {}
        }
    }
    let name = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if has(&["keys", "keyboard", "clavier"]) {
        "keyboard"
    } else if has(&["mouse", "anywhere", "master", "souris", "trackpad"]) {
        "mouse"
    } else if has(&["controller", "gamepad", "manette", "joy-con"]) {
        "gamepad"
    } else if has(&[
        "buds",
        "headphone",
        "headset",
        "airpods",
        "anc",
        "casque",
        "ecouteur",
        "écouteur",
    ]) {
        "headphones"
    } else if has(&["iphone", "phone", "pixel", "galaxy"]) {
        "phone"
    } else {
        "other"
    }
}

fn devices() -> Vec<BluetoothDevice> {
    let mut found = HashMap::new();
    gather(w!("BTHENUM"), &mut found);
    gather(w!("BTHLE"), &mut found);
    let mut list: Vec<BluetoothDevice> = found
        .into_values()
        .filter_map(|gathered| {
            let name = gathered.name.filter(|name| !name.is_empty())?;
            Some(BluetoothDevice {
                kind: kind_of(gathered.class, &name),
                name,
                connected: gathered.connected,
                battery: gathered.battery,
            })
        })
        .collect();
    list.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

fn state() -> Result<BluetoothState> {
    Ok(BluetoothState {
        on: radios::is_on(RadioKind::Bluetooth)?,
        devices: devices(),
    })
}

#[tauri::command]
pub async fn bluetooth_state() -> Result<BluetoothState, String> {
    winrt::blocking(state).await
}

#[tauri::command]
pub async fn set_bluetooth(app: AppHandle, on: bool) -> Result<(), String> {
    let done = winrt::blocking(move || radios::set_on(RadioKind::Bluetooth, on)).await;
    radios::announce(&app);
    done
}

#[cfg(test)]
mod tests {
    use super::kind_of;

    #[test]
    fn the_class_of_device_wins_over_the_name() {
        assert_eq!(kind_of(Some(0x240404), "Some Headset"), "headphones");
        assert_eq!(kind_of(Some(0x2508), "Some Controller"), "gamepad");
        assert_eq!(kind_of(Some(0x2540), "Whatever"), "keyboard");
        assert_eq!(kind_of(Some(0x2580), "Whatever"), "mouse");
    }

    #[test]
    fn low_energy_devices_are_recognised_by_name() {
        assert_eq!(kind_of(None, "Wireless Keyboard"), "keyboard");
        assert_eq!(kind_of(None, "Wireless Mouse"), "mouse");
        assert_eq!(kind_of(None, "Some Gizmo"), "other");
    }
}
