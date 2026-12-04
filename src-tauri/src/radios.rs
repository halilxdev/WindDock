//! Radios (Bluetooth, Wi-Fi) through `Windows.Devices.Radios`.

use anyhow::{Context, Result};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};

/// State of the first radio of a kind: `Some(true)` on, `Some(false)` off, `None` if there is
/// no such radio.
pub fn is_on(kind: RadioKind) -> Result<Option<bool>> {
    for radio in Radio::GetRadiosAsync()?.join()? {
        if radio.Kind()? == kind {
            return Ok(Some(radio.State()? == RadioState::On));
        }
    }
    Ok(None)
}

pub fn set_on(kind: RadioKind, on: bool) -> Result<()> {
    if Radio::RequestAccessAsync()?.join()? != RadioAccessStatus::Allowed {
        anyhow::bail!("access to the radios was denied");
    }
    let state = if on { RadioState::On } else { RadioState::Off };
    for radio in Radio::GetRadiosAsync()?.join()? {
        if radio.Kind()? == kind {
            let status = radio
                .SetStateAsync(state)?
                .join()
                .context("cannot change the radio state")?;
            if status != RadioAccessStatus::Allowed {
                anyhow::bail!("the radio change was denied");
            }
        }
    }
    Ok(())
}
