//! The standard Windows "Open" and "Save as" dialogs (`GetOpenFileNameW`, `GetSaveFileNameW`),
//! used to import and export themes, and to pick a wallpaper. They block until the user
//! answers, so call them from a thread that is not the main one (an async command).

use std::path::PathBuf;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::core::PCWSTR;

/// Longest path the dialog can return, in UTF-16 units.
const PATH_CAPACITY: usize = 1024;

/// NUL-terminated UTF-16.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// The filter: a label and a pattern, as the dialog wants them (`label\0pattern\0\0`).
fn filter(label: &str, pattern: &str) -> Vec<u16> {
    let mut units: Vec<u16> = label.encode_utf16().collect();
    units.push(0);
    units.extend(pattern.encode_utf16());
    units.extend([0, 0]);
    units
}

/// What the dialog returned: the text up to the first NUL.
fn path_from(buffer: &[u16]) -> Option<PathBuf> {
    let end = buffer.iter().position(|&unit| unit == 0)?;
    (end > 0).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..end])))
}

/// The files a dialog shows, and the extension it adds to a name typed without one.
struct Kind {
    pattern: &'static str,
    extension: &'static str,
}

const JSON: Kind = Kind {
    pattern: "*.json",
    extension: "json",
};
const PICTURES: Kind = Kind {
    pattern: "*.jpg;*.jpeg;*.png;*.webp;*.bmp",
    extension: "jpg",
};

/// Shows the dialog. `open` picks an existing file, otherwise it asks where to save.
fn show(
    owner: HWND,
    open: bool,
    kind: Kind,
    title: &str,
    filter_label: &str,
    default_name: &str,
) -> Option<PathBuf> {
    let filter = filter(filter_label, kind.pattern);
    let title = wide(title);
    let extension = wide(kind.extension);
    let mut buffer = vec![0u16; PATH_CAPACITY];
    let name: Vec<u16> = default_name
        .encode_utf16()
        .take(PATH_CAPACITY - 1)
        .collect();
    buffer[..name.len()].copy_from_slice(&name);

    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buffer.as_mut_ptr()),
        nMaxFile: PATH_CAPACITY as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: PCWSTR(extension.as_ptr()),
        Flags: if open {
            OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR
        } else {
            OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR
        },
        ..Default::default()
    };
    // SAFETY: `dialog` is fully initialised; the filter, title, extension and file buffer are
    // NUL-terminated (or sized by `nMaxFile`) and outlive the call, which returns only when the
    // dialog is closed. `owner` is a window handle of this process (or null).
    let accepted = unsafe {
        if open {
            GetOpenFileNameW(&mut dialog)
        } else {
            GetSaveFileNameW(&mut dialog)
        }
    };
    accepted.as_bool().then(|| path_from(&buffer)).flatten()
}

/// Asks the user for an existing `.json` file.
pub fn pick_open(owner: HWND, title: &str, filter_label: &str) -> Option<PathBuf> {
    show(owner, true, JSON, title, filter_label, "")
}

/// Asks the user for a picture.
pub fn pick_picture(owner: HWND, title: &str, filter_label: &str) -> Option<PathBuf> {
    show(owner, true, PICTURES, title, filter_label, "")
}

/// Asks the user where to save a `.json` file, suggesting `default_name`.
pub fn pick_save(
    owner: HWND,
    title: &str,
    filter_label: &str,
    default_name: &str,
) -> Option<PathBuf> {
    show(owner, false, JSON, title, filter_label, default_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filter_is_double_nul_terminated() {
        let units = filter("JSON", "*.json");
        assert_eq!(&units[units.len() - 2..], &[0, 0]);
        assert_eq!(
            units.iter().filter(|&&unit| unit == 0).count(),
            3,
            "label NUL, pattern NUL, final NUL"
        );
    }

    #[test]
    fn the_path_stops_at_the_first_nul() {
        let mut buffer: Vec<u16> = "a.json".encode_utf16().collect();
        buffer.extend([0, 7, 7]);
        assert_eq!(path_from(&buffer), Some(PathBuf::from("a.json")));
        assert_eq!(path_from(&[0, 1]), None, "nothing chosen");
    }
}
