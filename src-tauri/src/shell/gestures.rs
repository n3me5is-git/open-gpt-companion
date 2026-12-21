use super::{toggle, Shell};
use std::{
    sync::{atomic::Ordering::SeqCst, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Default)]
pub(super) struct Keys {
    pub(super) active: Mutex<Option<Shortcut>>,
    pending: Mutex<Option<Instant>>,
}

const DELAY: Duration = Duration::from_millis(320);

#[cfg(windows)]
fn down(code: u16) -> bool {
    unsafe { GetAsyncKeyState(code as i32) < 0 }
}
#[cfg(not(windows))]
fn held(mods:Modifiers)->bool{!mods.is_empty()}
#[cfg(windows)]
fn held(mods: Modifiers) -> bool {
    (!mods.contains(Modifiers::ALT) || down(VK_MENU))
        && (!mods.contains(Modifiers::CONTROL) || down(VK_CONTROL))
        && (!mods.contains(Modifiers::SHIFT) || down(VK_SHIFT))
        && (!mods.intersects(Modifiers::SUPER | Modifiers::META) || down(VK_LWIN) || down(VK_RWIN))
}

fn pressed(app: &AppHandle, key: &Shortcut) {
    let state = app.state::<Shell>();
    let keys = &state.keys;
    if keys.active.lock().unwrap().as_ref() != Some(key) {
        return;
    }
    // RegisterHotKey uses MOD_NOREPEAT. A second press means a separate key down.
    crate::diagnostics::record("first", "global", true, 0);
    let now = Instant::now();
    let mods = key.mods;
    let continuous = crate::settings(app)["secondEnabled"]!=false && !mods.is_empty() && held(mods);
    let mut pending = keys.pending.lock().unwrap();
    let previous = pending.take();
    let twice = continuous && previous.is_some_and(|t| now.duration_since(t) <= DELAY);
    if continuous && !twice {
        *pending = Some(now);
    }
    drop(pending);
    let a = app.clone();
    thread::spawn(move || {
        if twice {
            toggle(&a, "second", false);
            return;
        }
        if previous.is_some() {
            toggle(&a, "first", false);
        }
        if !continuous {
            toggle(&a, "first", false);
            return;
        }
        let state = a.state::<Shell>();
        loop {
            thread::sleep(Duration::from_millis(8));
            let mut slot = state.keys.pending.lock().unwrap();
            if *slot != Some(now) {
                return;
            }
            if now.elapsed() >= DELAY || !held(mods) {
                *slot = None;
                drop(slot);
                toggle(&a, "first", false);
                return;
            }
        }
    });
}

pub(super) fn register(app: &AppHandle, text: &str) -> Result<(), String> {
    let state = app.state::<Shell>();
    let keys = &state.keys;
    let next = if text.trim().is_empty() {
        None
    } else {
        Some(text.trim().parse::<Shortcut>().map_err(super::err)?)
    };
    let old = *keys.active.lock().unwrap();
    if old == next {
        return Ok(());
    }
    let global = app.global_shortcut();
    // Keep the working binding when Windows rejects an occupied shortcut.
    if let Some(key) = next {
        global
            .on_shortcut(key, |app, key, event| {
                if event.state() == ShortcutState::Pressed {
                    pressed(app, key);
                }
            })
            .map_err(|e| format!("{text}: {e}"))?;
    }
    if let Some(key) = old {
        if let Err(e) = global.unregister(key) {
            if let Some(new) = next {
                let _ = global.unregister(new);
            }
            return Err(e.to_string());
        }
    }
    *keys.active.lock().unwrap() = next;
    *keys.pending.lock().unwrap() = None;
    Ok(())
}

// Tray emits DOWN, UP, DOUBLE, UP. Only handle DOWN and DOUBLE.
// A pinned launch instead arrives as two argv deliveries. Keep timers separate.
pub(super) fn click(app: &AppHandle, source: usize, double: bool) {
    let state = app.state::<Shell>();
    let slot = &state.clicks[source];
    let ticket = slot.fetch_add(1, SeqCst) + 1;
    let twice = double || (source == 1 && ticket % 2 == 0);
    if double && ticket % 2 == 1 {
        slot.fetch_add(1, SeqCst);
    }
    #[cfg(not(windows))]
    let delay=Duration::from_millis(400);
    #[cfg(windows)]
    let delay = Duration::from_millis(unsafe { GetDoubleClickTime() } as u64);
    let app = app.clone();
    thread::spawn(move || {
        let state = app.state::<Shell>();
        if !twice {
            thread::sleep(delay);
            if state.clicks[source]
                .compare_exchange(ticket, ticket + 1, SeqCst, SeqCst)
                .is_err()
            {
                return;
            }
        }
        if state.main_click.load(SeqCst) {
            toggle(&app, "main", true);
        } else {
            toggle(&app, if twice && crate::settings(&app)["secondEnabled"]!=false { "second" } else { "first" }, false);
        }
    });
}
