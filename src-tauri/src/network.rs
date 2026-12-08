//! Network: the active connection (Wi-Fi, Ethernet...) and the Wi-Fi networks around.

use anyhow::{Context, Result};
use serde::Serialize;
use tauri::AppHandle;
use windows::Devices::Radios::RadioKind;
use windows::Devices::WiFi::{
    WiFiAccessStatus, WiFiAdapter, WiFiAvailableNetwork, WiFiConnectionStatus, WiFiReconnectionKind,
};
use windows::Networking::Connectivity::{NetworkAuthenticationType, NetworkInformation};
use windows::Security::Credentials::PasswordCredential;
use windows::core::HSTRING;

use crate::{radios, winrt};

/// IANA interface types we tell apart.
const IANA_ETHERNET: u32 = 6;
const IANA_WIFI: u32 = 71;

/// Mirrored by `ActiveConnection` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct ActiveConnection {
    /// `wifi`, `ethernet` or `other`.
    pub kind: String,
    pub name: String,
    /// 0 to 4 for Wi-Fi.
    pub signal: Option<u8>,
}

/// Mirrored by `WifiNetwork` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct WifiNetwork {
    pub ssid: String,
    /// 0 to 4.
    pub signal: u8,
    pub secured: bool,
    pub connected: bool,
}

/// Mirrored by `NetworkState` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct NetworkState {
    pub connection: Option<ActiveConnection>,
    /// `None`: no Wi-Fi adapter.
    pub wifi_on: Option<bool>,
    pub networks: Vec<WifiNetwork>,
}

fn adapter() -> Result<Option<WiFiAdapter>> {
    if WiFiAdapter::RequestAccessAsync()?.join()? != WiFiAccessStatus::Allowed {
        return Ok(None);
    }
    Ok(WiFiAdapter::FindAllAdaptersAsync()?
        .join()?
        .into_iter()
        .next())
}

fn connection() -> Option<ActiveConnection> {
    let profile = NetworkInformation::GetInternetConnectionProfile().ok()?;
    let kind = match profile.NetworkAdapter().ok()?.IanaInterfaceType().ok()? {
        IANA_ETHERNET => "ethernet",
        IANA_WIFI => "wifi",
        _ => "other",
    };
    let signal = (kind == "wifi")
        .then(|| {
            profile
                .GetSignalBars()
                .ok()
                .and_then(|bars| bars.Value().ok())
        })
        .flatten();
    Some(ActiveConnection {
        kind: kind.to_string(),
        name: profile.ProfileName().ok()?.to_string(),
        signal,
    })
}

/// The networks of the last scan, strongest first, the connected one on top.
fn networks(adapter: &WiFiAdapter) -> Result<Vec<WifiNetwork>> {
    let connected = adapter
        .NetworkAdapter()
        .and_then(|network| network.GetConnectedProfileAsync())
        .and_then(|operation| operation.join())
        .and_then(|profile| profile.ProfileName())
        .map(|name| name.to_string())
        .ok();
    let mut list: Vec<WifiNetwork> = Vec::new();
    for network in adapter.NetworkReport()?.AvailableNetworks()? {
        let ssid = network.Ssid()?.to_string();
        // Hidden networks have no name, and a network can show up through several access points.
        if ssid.is_empty() || list.iter().any(|known| known.ssid == ssid) {
            continue;
        }
        let secured = network.SecuritySettings()?.NetworkAuthenticationType()?
            != NetworkAuthenticationType::None;
        list.push(WifiNetwork {
            connected: connected.as_deref() == Some(ssid.as_str()),
            ssid,
            signal: network.SignalBars()?,
            secured,
        });
    }
    list.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then(b.signal.cmp(&a.signal))
            .then_with(|| a.ssid.cmp(&b.ssid))
    });
    Ok(list)
}

fn state() -> Result<NetworkState> {
    let wifi_on = radios::is_on(RadioKind::WiFi)?;
    let networks = match (wifi_on, adapter()?) {
        (Some(true), Some(adapter)) => networks(&adapter)?,
        _ => Vec::new(),
    };
    Ok(NetworkState {
        connection: connection(),
        wifi_on,
        networks,
    })
}

/// Only the connection in use (cheap: no scan), for the dock's network icon.
#[tauri::command]
pub async fn network_link() -> Result<Option<ActiveConnection>, String> {
    winrt::blocking(|| Ok(connection())).await
}

#[tauri::command]
pub async fn network_state() -> Result<NetworkState, String> {
    winrt::blocking(state).await
}

/// Scans for networks (takes a few seconds) and returns the fresh list.
#[tauri::command]
pub async fn wifi_scan() -> Result<NetworkState, String> {
    winrt::blocking(|| {
        if let Some(adapter) = adapter()? {
            adapter
                .ScanAsync()?
                .join()
                .context("the Wi-Fi scan failed")?;
        }
        state()
    })
    .await
}

#[tauri::command]
pub async fn set_wifi(app: AppHandle, on: bool) -> Result<(), String> {
    let done = winrt::blocking(move || radios::set_on(RadioKind::WiFi, on)).await;
    radios::announce(&app);
    done
}

#[tauri::command]
pub async fn wifi_disconnect(app: AppHandle) -> Result<(), String> {
    let done = winrt::blocking(|| {
        if let Some(adapter) = adapter()? {
            adapter.Disconnect()?;
        }
        Ok(())
    })
    .await;
    radios::announce(&app);
    done
}

/// Connects to `ssid`. Returns `connected`, `needs-password` (a secured network with no saved
/// profile and no password given) or `failed`.
#[tauri::command]
pub async fn wifi_connect(
    app: AppHandle,
    ssid: String,
    password: Option<String>,
) -> Result<String, String> {
    let done = winrt::blocking(move || {
        let Some(adapter) = adapter()? else {
            return Ok("failed".to_string());
        };
        let target: Option<WiFiAvailableNetwork> = adapter
            .NetworkReport()?
            .AvailableNetworks()?
            .into_iter()
            .find(|network| network.Ssid().is_ok_and(|name| name == ssid.as_str()));
        let Some(target) = target else {
            return Ok("failed".to_string());
        };

        let status = match password.filter(|text| !text.is_empty()) {
            Some(password) => {
                let credential = PasswordCredential::new()?;
                credential.SetPassword(&HSTRING::from(password))?;
                adapter
                    .ConnectWithPasswordCredentialAsync(
                        &target,
                        WiFiReconnectionKind::Automatic,
                        &credential,
                    )?
                    .join()?
                    .ConnectionStatus()?
            }
            None => adapter
                .ConnectAsync(&target, WiFiReconnectionKind::Automatic)?
                .join()?
                .ConnectionStatus()?,
        };
        Ok(match status {
            WiFiConnectionStatus::Success => "connected",
            WiFiConnectionStatus::InvalidCredential | WiFiConnectionStatus::UnspecifiedFailure => {
                "needs-password"
            }
            _ => "failed",
        }
        .to_string())
    })
    .await;
    radios::announce(&app);
    done
}
