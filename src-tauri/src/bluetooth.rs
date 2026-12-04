//! Bluetooth: radio state, paired devices, their connection state and battery level.
//!
//! Devices and batteries come from the Windows device tree (SetupAPI): classic devices and
//! Low Energy devices expose a "connected" flag and, when they report it, a battery level
//! (property `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2`, on the device or on one of its
//! services). Nodes of one physical device share a container id.

use std::collections::HashMap;

use anyhow::Result;
use serde::Serialize;
use windows::core::{w, GUID, PCWSTR};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::Devices::Radios::RadioKind;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW, DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO,
    SP_DEVINFO_DATA,
};
use windows::Win32::Devices::Properties::DEVPROPTYPE;

use crate::{radios, winrt};

/// Mirrored by `BluetoothDevice` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct BluetoothDevice {
    pub name: String,
    pub connected: bool,
    /// 0 to 100, when the device reports it.
    pub battery: Option<u8>,
}

/// Mirrored by `BluetoothState` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct BluetoothState {
    /// `None`: this computer has no Bluetooth radio.
    pub on: Option<bool>,
    pub devices: Vec<BluetoothDevice>,
}

const fn key(fmtid: u128, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY { fmtid: GUID::from_u128(fmtid), pid }
}

const FRIENDLY_NAME: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14);
const CONTAINER_ID: DEVPROPKEY = key(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c, 2);
const IS_CONNECTED: DEVPROPKEY = key(0x83da6326_97a6_4088_9453_a1923f573b29, 15);
const BATTERY: DEVPROPKEY = key(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5, 2);

/// Raw bytes of a device property, if the device has it.
fn property(set: HDEVINFO, data: &SP_DEVINFO_DATA, wanted: &DEVPROPKEY) -> Option<Vec<u8>> {
    let mut kind = DEVPROPTYPE(0);
    let mut buffer = vec![0u8; 512];
    let mut size = 0u32;
    // SAFETY: `set` and `data` come from the enumeration below; the out-pointers and the
    // buffer are valid for the call.
    unsafe {
        SetupDiGetDevicePropertyW(set, data, wanted, &mut kind, Some(&mut buffer), Some(&mut size), 0).ok()?;
    }
    buffer.truncate(size as usize);
    Some(buffer)
}

fn text(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    String::from_utf16_lossy(&units).trim_end_matches('\0').to_string()
}

fn instance_id(set: HDEVINFO, data: &SP_DEVINFO_DATA) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: `buffer` is valid for the call; `set` and `data` come from the enumeration.
    let ok = unsafe { SetupDiGetDeviceInstanceIdW(set, data, Some(&mut buffer), None).is_ok() };
    if ok {
        let len = buffer.iter().position(|unit| *unit == 0).unwrap_or(buffer.len());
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
}

/// Walks the devices of one enumerator (`BTHENUM`: classic, `BTHLE`: Low Energy).
fn gather(enumerator: PCWSTR, found: &mut HashMap<Vec<u8>, Gathered>) {
    // SAFETY: SetupAPI enumeration; the device list is destroyed before returning and
    // `data` is initialised with its size as the API requires.
    unsafe {
        let Ok(set) = SetupDiGetClassDevsW(None, enumerator, None, DIGCF_ALLCLASSES | DIGCF_PRESENT) else {
            return;
        };
        let mut index = 0;
        loop {
            let mut data = SP_DEVINFO_DATA { cbSize: size_of::<SP_DEVINFO_DATA>() as u32, ..Default::default() };
            if SetupDiEnumDeviceInfo(set, index, &mut data).is_err() {
                break;
            }
            index += 1;
            let Some(container) = property(set, &data, &CONTAINER_ID) else { continue };
            let entry = found.entry(container).or_default();
            if let Some(level) = property(set, &data, &BATTERY).and_then(|bytes| bytes.first().copied()) {
                entry.battery = Some(level.min(100));
            }
            // The node of the device itself (not one of its services) has the name and the
            // connection state.
            let id = instance_id(set, &data).to_uppercase();
            if id.starts_with("BTHENUM\\DEV_") || id.starts_with("BTHLE\\DEV_") {
                entry.name = property(set, &data, &FRIENDLY_NAME).map(|bytes| text(&bytes));
                entry.connected = property(set, &data, &IS_CONNECTED).is_some_and(|bytes| bytes.first() == Some(&0xFF) || bytes.first() == Some(&1));
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
    }
}

fn devices() -> Vec<BluetoothDevice> {
    let mut found = HashMap::new();
    gather(w!("BTHENUM"), &mut found);
    gather(w!("BTHLE"), &mut found);
    let mut list: Vec<BluetoothDevice> = found
        .into_values()
        .filter_map(|gathered| {
            Some(BluetoothDevice {
                name: gathered.name.filter(|name| !name.is_empty())?,
                connected: gathered.connected,
                battery: gathered.battery,
            })
        })
        .collect();
    list.sort_by(|a, b| b.connected.cmp(&a.connected).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    list
}

fn state() -> Result<BluetoothState> {
    Ok(BluetoothState { on: radios::is_on(RadioKind::Bluetooth)?, devices: devices() })
}

#[tauri::command]
pub async fn bluetooth_state() -> Result<BluetoothState, String> {
    winrt::blocking(state).await
}

#[tauri::command]
pub async fn set_bluetooth(on: bool) -> Result<(), String> {
    winrt::blocking(move || radios::set_on(RadioKind::Bluetooth, on)).await
}
