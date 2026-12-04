//! The media player of the dock: what plays now and the previous / play / next controls,
//! through the Windows media sessions (`Windows.Media.Control`): the same sessions that feed
//! the volume flyout of Windows, so Spotify, browsers, VLC and most players show up.
//!
//! Only titles and covers of what plays on this PC are read, and they stay on this PC.

use anyhow::{Context, Result, bail};
use serde::Serialize;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::{DataReader, IInputStream};
use windows::core::Interface;

use crate::winrt::blocking;

/// A cover bigger than this is ignored (the dock shows a small square).
const MAX_COVER_BYTES: u64 = 2 * 1024 * 1024;

/// Mirrored by `MediaState` in `src/types.ts`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct MediaState {
    /// Something is playing or paused (a media session exists).
    pub available: bool,
    /// Identifies the current track: changes with the title, the artist or the app.
    pub track: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub can_previous: bool,
    pub can_next: bool,
    pub can_toggle: bool,
    /// The cover as a data URL, only when the track differs from the one the page already
    /// has (`known`): a cover is big and would otherwise travel at every poll.
    pub cover: Option<String>,
}

/// `data:` URL of a byte buffer (the cover), without any external crate.
fn data_url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mime = match bytes {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [b'R', b'I', b'F', b'F', ..] => "image/webp",
        _ => "image/jpeg",
    };
    let mut text = format!("data:{mime};base64,");
    for chunk in bytes.chunks(3) {
        let value = chunk.iter().enumerate().fold(0u32, |acc, (index, byte)| {
            acc | u32::from(*byte) << (16 - 8 * index)
        });
        for index in 0..4 {
            if index <= chunk.len() {
                text.push(char::from(
                    ALPHABET[(value >> (18 - 6 * index) & 63) as usize],
                ));
            } else {
                text.push('=');
            }
        }
    }
    text
}

fn current_session() -> Result<Option<Session>> {
    let manager = Manager::RequestAsync()?.join()?;
    Ok(manager.GetCurrentSession().ok())
}

fn cover_of(session: &Session) -> Option<String> {
    let properties = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let reference = properties.Thumbnail().ok()?;
    let stream = reference.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > MAX_COVER_BYTES {
        return None;
    }
    let input: IInputStream = stream.cast().ok()?;
    let reader = DataReader::CreateDataReader(&input).ok()?;
    let loaded = reader.LoadAsync(size as u32).ok()?.join().ok()? as usize;
    let mut bytes = vec![0u8; loaded];
    reader.ReadBytes(&mut bytes).ok()?;
    Some(data_url(&bytes))
}

fn read_state(known: Option<&str>) -> Result<MediaState> {
    let Some(session) = current_session()? else {
        return Ok(MediaState::default());
    };
    let properties = session.TryGetMediaPropertiesAsync()?.join()?;
    let title = properties.Title()?.to_string();
    let artist = properties.Artist()?.to_string();
    let app = session.SourceAppUserModelId()?.to_string();
    let track = format!("{app}\n{title}\n{artist}");
    let playback = session.GetPlaybackInfo()?;
    let controls = playback.Controls()?;
    Ok(MediaState {
        available: true,
        cover: if known == Some(track.as_str()) {
            None
        } else {
            cover_of(&session)
        },
        track,
        title,
        artist,
        playing: playback.PlaybackStatus()? == Status::Playing,
        can_previous: controls.IsPreviousEnabled()?,
        can_next: controls.IsNextEnabled()?,
        can_toggle: controls.IsPlayPauseToggleEnabled()?
            || controls.IsPlayEnabled()?
            || controls.IsPauseEnabled()?,
    })
}

/// What plays now. `known` is the track the page already has the cover of.
#[tauri::command]
pub async fn media_state(known: Option<String>) -> Result<MediaState, String> {
    blocking(move || read_state(known.as_deref())).await
}

/// `previous`, `toggle` (play or pause) or `next` on the current media session.
#[tauri::command]
pub async fn media_control(action: String) -> Result<(), String> {
    blocking(move || {
        let session = current_session()?.context("nothing is playing")?;
        let done = match action.as_str() {
            "previous" => session.TrySkipPreviousAsync()?.join()?,
            "toggle" => session.TryTogglePlayPauseAsync()?.join()?,
            "next" => session.TrySkipNextAsync()?.join()?,
            _ => bail!("unknown media action"),
        };
        if !done {
            bail!("the player refused the command");
        }
        Ok(())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64_with_padding() {
        let url = |bytes: &[u8]| {
            data_url(bytes)
                .rsplit(',')
                .next()
                .unwrap_or_default()
                .to_string()
        };
        assert_eq!(url(b"Man"), "TWFu");
        assert_eq!(url(b"Ma"), "TWE=");
        assert_eq!(url(b"M"), "TQ==");
        assert_eq!(url(b""), "");
    }

    #[test]
    fn guesses_the_image_type() {
        assert!(data_url(&[0x89, b'P', b'N', b'G']).starts_with("data:image/png;"));
        assert!(data_url(&[0xFF, 0xD8, 0xFF]).starts_with("data:image/jpeg;"));
    }

    #[test]
    #[ignore = "reads what plays on this machine"]
    fn prints_the_current_media() {
        let state = read_state(None).expect("media state");
        println!(
            "{} | {} - {} | playing={} | cover={}",
            state.available,
            state.artist,
            state.title,
            state.playing,
            state.cover.as_ref().map_or(0, String::len)
        );
    }
}
