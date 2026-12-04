//! Number of tabs of a window (browsers, File Explorer, Terminal, Notepad...), read through
//! UI Automation, the Windows accessibility API: a tab strip is a list of "tab items". Only
//! the app's own interface is walked, never a page's content (a web page has "tabs" of its
//! own, like the YouTube filters). Apps that draw their tabs inside a page (VS Code and other
//! Electron apps) have none to read.

use std::sync::OnceLock;
use std::sync::mpsc::{self, Sender};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomation2, IUIAutomationElement, IUIAutomationTreeWalker,
    UIA_DocumentControlTypeId, UIA_TabItemControlTypeId,
};
use windows::core::Interface;

/// Deeper than any tab strip we know (Brave's is about 15 levels down).
const MAX_DEPTH: u32 = 25;
/// Elements visited at most per window (Explorer, the largest, needs about 140).
const MAX_ELEMENTS: u32 = 1500;
/// A window that does not answer within this is skipped (milliseconds).
const TIMEOUT_MS: u32 = 1000;

struct Walk<'a> {
    walker: &'a IUIAutomationTreeWalker,
    visited: u32,
}

impl Walk<'_> {
    /// Tab items of the first element that has some (depth first), or 0.
    fn count(&mut self, element: &IUIAutomationElement, depth: u32) -> u32 {
        if depth > MAX_DEPTH || self.visited > MAX_ELEMENTS {
            return 0;
        }
        let mut items = 0;
        let mut children = Vec::new();
        // SAFETY: UI Automation calls on elements we own; each is released when dropped.
        let mut child = unsafe { self.walker.GetFirstChildElement(element) }.ok();
        while let Some(current) = child {
            self.visited += 1;
            // SAFETY: same as above.
            match unsafe { current.CurrentControlType() } {
                Ok(kind) if kind == UIA_TabItemControlTypeId => items += 1,
                // A page: its content is not the app's interface.
                Ok(kind) if kind == UIA_DocumentControlTypeId => {}
                Ok(_) => children.push(current.clone()),
                Err(_) => {}
            }
            // SAFETY: same as above.
            child = unsafe { self.walker.GetNextSiblingElement(&current) }.ok();
        }
        if items > 0 {
            return items;
        }
        for element in &children {
            let found = self.count(element, depth + 1);
            if found > 0 {
                return found;
            }
        }
        0
    }
}

/// A request to the tabs thread: a window handle (as a number), and where to answer.
type Job = (isize, Sender<Option<u32>>);

/// The thread that reads the tabs, one window after the other: reading another app's
/// interface takes tens of milliseconds and must never run on the main thread.
fn tabs_thread() -> Option<&'static Sender<Job>> {
    static THREAD: OnceLock<Option<Sender<Job>>> = OnceLock::new();
    THREAD
        .get_or_init(|| {
            let (sender, receiver) = mpsc::channel::<Job>();
            std::thread::Builder::new()
                .name("tabs".into())
                .spawn(move || {
                    // SAFETY: COM set up once for this thread, then the UI Automation object
                    // created and used on it only.
                    let walker = unsafe {
                        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                        CoCreateInstance::<_, IUIAutomation>(
                            &CUIAutomation,
                            None,
                            CLSCTX_INPROC_SERVER,
                        )
                        .ok()
                        .and_then(|automation| {
                            // A hung window must not hold the thread for long.
                            if let Ok(timeouts) = automation.cast::<IUIAutomation2>() {
                                let _ = timeouts.SetConnectionTimeout(TIMEOUT_MS);
                                let _ = timeouts.SetTransactionTimeout(TIMEOUT_MS);
                            }
                            let walker = automation.ControlViewWalker().ok()?;
                            Some((automation, walker))
                        })
                    };
                    for (hwnd, reply) in receiver {
                        let count = walker.as_ref().and_then(|(automation, walker)| {
                            let hwnd = windows::Win32::Foundation::HWND(hwnd as *mut _);
                            // SAFETY: the handle was checked by the caller; UI Automation
                            // fails cleanly if the window is gone meanwhile.
                            let element = unsafe { automation.ElementFromHandle(hwnd) }.ok()?;
                            let found = Walk { walker, visited: 0 }.count(&element, 0);
                            (found > 0).then_some(found)
                        });
                        let _ = reply.send(count);
                    }
                })
                .ok()
                .map(|_| sender)
        })
        .as_ref()
}

/// Number of tabs of one of our listed windows, or `None` when it shows no tab strip.
#[tauri::command]
pub async fn window_tabs(id: i64) -> Option<u32> {
    let hwnd = crate::window_tracker::hwnd_from_id(id);
    if !crate::window_tracker::is_taskbar_window(hwnd) {
        return None;
    }
    let (reply, answer) = mpsc::channel();
    tabs_thread()?.send((hwnd.0 as isize, reply)).ok()?;
    tauri::async_runtime::spawn_blocking(move || answer.recv().ok().flatten())
        .await
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW};
    use windows::core::BOOL;

    unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the Vec passed below, alive for the whole enumeration.
        unsafe { (*(list.0 as *mut Vec<isize>)).push(hwnd.0 as isize) };
        BOOL(1)
    }

    #[test]
    #[ignore = "reads this machine's open windows"]
    fn prints_tab_counts() {
        let mut list: Vec<isize> = Vec::new();
        // SAFETY: `collect` only pushes into `list`, which outlives the call.
        unsafe {
            let _ = EnumWindows(Some(collect), LPARAM(&mut list as *mut _ as isize));
        }
        for raw in list {
            let hwnd = HWND(raw as *mut _);
            if !crate::window_tracker::is_taskbar_window(hwnd) {
                continue;
            }
            let mut title = [0u16; 60];
            // SAFETY: `title` is a writable buffer.
            let len = unsafe { GetWindowTextW(hwnd, &mut title) } as usize;
            let start = std::time::Instant::now();
            let (reply, answer) = mpsc::channel();
            tabs_thread()
                .expect("tabs thread")
                .send((raw, reply))
                .expect("send");
            let count = answer.recv().expect("answer");
            println!(
                "{count:?} tabs, {} ms: {}",
                start.elapsed().as_millis(),
                String::from_utf16_lossy(&title[..len])
            );
        }
    }
}
