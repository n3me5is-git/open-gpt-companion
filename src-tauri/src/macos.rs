//! macOS 14+. AX and logical Tauri coordinates use top-left screen points.
use sha2::{Digest, Sha256};
use std::{
    ffi::{c_char, c_void, CStr},
    ptr,
    sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, Mutex},
    thread::sleep,
    time::Duration,
};
use tauri::{webview::WebviewBuilder, LogicalPosition, LogicalSize, Window, Wry};

pub fn store_id(account: &str, demo: bool) -> [u8; 16] {
    let digest = Sha256::new()
        .chain_update(b"open-gpt-companion/webkit/v1\0")
        .chain_update([u8::from(demo)])
        .chain_update(account.as_bytes())
        .finalize();
    let mut id = [0; 16];
    id.copy_from_slice(&digest[..16]);
    id
}

#[allow(deprecated)] // Keep the requested macOS-specific WebKit API on Tauri 2.13.
pub fn profile(
    builder: WebviewBuilder<Wry>,
    _directory: std::path::PathBuf,
    account: &str,
    demo: bool,
) -> WebviewBuilder<Wry> {
    builder.data_store_identifier(store_id(account, demo))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect(i32, i32, i32, i32); // x, y, width, height

impl Rect {
    fn overlap(self, other: Self) -> i64 {
        let w = (self.0 + self.2).min(other.0 + other.2) - self.0.max(other.0);
        let h = (self.1 + self.3).min(other.1 + other.3) - self.1.max(other.1);
        i64::from(w.max(0)) * i64::from(h.max(0))
    }

    fn split(self, left: bool, width: i32) -> Option<(Self, Self)> {
        let Self(x, y, w, h) = self;
        let bar = width.clamp(360, 720).min(w * 45 / 100);
        if bar < 360 || h < 360 {
            return None;
        }
        Some((
            Self(if left { x } else { x + w - bar }, y, bar, h),
            Self(if left { x + bar } else { x }, y, w - bar, h),
        ))
    }
}

type Ref = *const c_void;
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXUIElementCreateSystemWide() -> Ref;
    fn AXUIElementGetPid(element: Ref, pid: *mut i32) -> i32;
    fn AXUIElementSetMessagingTimeout(element: Ref, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(element: Ref, key: Ref, value: *mut Ref) -> i32;
    fn AXUIElementIsAttributeSettable(element: Ref, key: Ref, result: *mut u8) -> i32;
    fn AXUIElementSetAttributeValue(element: Ref, key: Ref, value: Ref) -> i32;
    fn AXValueCreate(kind: u32, data: Ref) -> Ref;
    fn AXValueGetValue(value: Ref, kind: u32, data: *mut c_void) -> u8;
    fn AXValueGetTypeID() -> usize;
    fn AXUIElementGetTypeID() -> usize;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFStringCreateWithCString(allocator: Ref, bytes: *const c_char, encoding: u32) -> Ref;
    fn CFRelease(value: Ref);
    fn CFGetTypeID(value: Ref) -> usize;
    fn CFEqual(a: Ref, b: Ref) -> u8;
    static kCFBooleanFalse: Ref;
}

// Own exactly one Create/Copy reference. Only the retained AX window crosses
// threads, with exclusive access via PAIR. No AppKit pointers are transferred.
struct Owned(Ref);
unsafe impl Send for Owned {}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

impl Owned {
    fn new(raw: Ref) -> Option<Self> {
        if raw.is_null() { None } else { Some(Self(raw)) }
    }

    fn key(name: &CStr) -> Option<Self> {
        Self::new(unsafe { CFStringCreateWithCString(ptr::null(), name.as_ptr(), 0x08000100) })
    }

    fn get(&self, name: &CStr) -> Option<Self> {
        let key = Self::key(name)?;
        let mut raw = ptr::null();
        (unsafe { AXUIElementCopyAttributeValue(self.0, key.0, &mut raw) } == 0)
            .then_some(())?;
        Self::new(raw)
    }

    fn element(&self, name: &CStr) -> Option<Self> {
        let value = self.get(name)?;
        (unsafe { CFGetTypeID(value.0) == AXUIElementGetTypeID() }).then_some(value)
    }

    fn focused() -> Option<Self> {
        // Unlike AXIsProcessTrustedWithOptions, this never requests permission.
        if unsafe { AXIsProcessTrusted() } == 0 {
            return None;
        }
        let system = Self::new(unsafe { AXUIElementCreateSystemWide() })?;
        let app = system.element(c"AXFocusedApplication")?;
        let window = app.element(c"AXFocusedWindow")?;
        let mut pid = 0;
        unsafe {
            if AXUIElementGetPid(window.0, &mut pid) != 0 || pid <= 0
                || pid as u32 == std::process::id()
                || AXUIElementSetMessagingTimeout(window.0, 0.25) != 0
            {
                return None;
            }
        }
        let subrole = window.get(c"AXSubrole")?;
        let standard = Self::key(c"AXStandardWindow")?;
        if unsafe { CFEqual(subrole.0, standard.0) } == 0 {
            return None;
        }
        for name in [c"AXPosition", c"AXSize"] {
            let key = Self::key(name)?;
            let mut writable = 0;
            if unsafe { AXUIElementIsAttributeSettable(window.0, key.0, &mut writable) } != 0
                || writable == 0
            {
                return None;
            }
        }
        Some(window)
    }

    fn normal(&self) -> bool {
        [c"AXMinimized", c"AXFullScreen"].iter().all(|key| {
            self.get(key).is_some_and(|v| unsafe { v.0 == kCFBooleanFalse })
        })
    }

    // AXValue CGPoint (1) and CGSize (2) each contain two 64-bit CGFloats.
    fn read(&self, name: &CStr, kind: u32) -> Option<[i32; 2]> {
        let value = self.get(name)?;
        let mut data = [0.0_f64; 2];
        unsafe {
            if CFGetTypeID(value.0) != AXValueGetTypeID()
                || AXValueGetValue(value.0, kind, data.as_mut_ptr().cast()) == 0
            {
                return None;
            }
        }
        data.iter().all(|v| v.abs() < 10_000_000.).then(|| data.map(|v| v.round() as i32))
    }

    fn frame(&self) -> Option<Rect> {
        let [x, y] = self.read(c"AXPosition", 1)?;
        let [w, h] = self.read(c"AXSize", 2)?;
        (w > 0 && h > 0).then_some(Rect(x, y, w, h))
    }

    fn write(&self, name: &CStr, kind: u32, a: i32, b: i32) -> Option<()> {
        let key = Self::key(name)?;
        let data = [f64::from(a), f64::from(b)];
        let value = Self::new(unsafe { AXValueCreate(kind, data.as_ptr().cast()) })?;
        (unsafe { AXUIElementSetAttributeValue(self.0, key.0, value.0) } == 0).then_some(())
    }

    fn place(&self, target: Rect) -> bool {
        let Rect(x, y, w, h) = target;
        for _ in 0..2 {
            if !self.normal() {
                return false;
            }
            // Shrink before moving, then retry size after any edge constraints.
            if self.frame() != Some(target) {
                let _ = self.write(c"AXSize", 2, w, h);
                let _ = self.write(c"AXPosition", 1, x, y);
                let _ = self.write(c"AXSize", 2, w, h);
            }
            sleep(Duration::from_millis(40));
            if self.frame() == Some(target) {
                sleep(Duration::from_millis(35));
                return self.frame() == Some(target) && self.normal();
            }
        }
        false
    }
}

fn panel_frame(window: &Window) -> Option<Rect> {
    let scale = window.scale_factor().ok()?;
    let p = window.outer_position().ok()?.to_logical::<i32>(scale);
    let s = window.outer_size().ok()?.to_logical::<i32>(scale);
    Some(Rect(p.x, p.y, s.width, s.height))
}

fn set_panel(window: &Window, Rect(x, y, w, h): Rect) -> bool {
    let moved = window.set_position(LogicalPosition::new(x, y)).is_ok();
    window.set_size(LogicalSize::new(w, h)).is_ok() && moved
}

struct Pair {
    peer: Owned,
    before: Rect,
    placed: Rect,
    window: Window,
    floating: Rect,
    panel: Rect,
}

static PAIR: Mutex<Option<Pair>> = Mutex::new(None);
static PREPARING: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicUsize = AtomicUsize::new(0);

pub fn active() -> bool {
    ACTIVE.load(SeqCst)
}

pub fn restore() {
    GENERATION.fetch_add(1, SeqCst);
    let mut slot = PAIR.lock().unwrap_or_else(|e| e.into_inner());
    let Some(pair) = slot.take() else { return };
    ACTIVE.store(false, SeqCst);
    if pair.peer.normal() && pair.peer.frame() == Some(pair.placed) {
        pair.peer.place(pair.before);
    }
    // A worker's Tauri getters can wait on the main thread calling restore.
    // Never hold PAIR across any Tauri call.
    drop(slot);
    if panel_frame(&pair.window) == Some(pair.panel) {
        set_panel(&pair.window, pair.floating);
    }
}

pub fn dock(window: &Window, side: &str, width: i32) -> bool {
    let generation = GENERATION.load(SeqCst);
    if window.label() != crate::shell::side_owner() || !matches!(side, "left" | "right") {
        return false;
    }
    if active() {
        return true;
    }
    if PREPARING.swap(true, SeqCst) {
        return false;
    }
    let paired = prepare(window, side == "left", width, generation).is_some();
    PREPARING.store(false, SeqCst);
    paired
}

fn prepare(window: &Window, left: bool, width: i32, generation: usize) -> Option<()> {
    let peer = Owned::focused()?;
    let before = peer.frame()?;
    if !peer.normal() {
        return None;
    }
    let area = window.available_monitors().ok()?.iter().map(|m| {
        let work = m.work_area();
        let p = work.position.to_logical::<i32>(m.scale_factor());
        let s = work.size.to_logical::<i32>(m.scale_factor());
        Rect(p.x, p.y, s.width, s.height)
    }).filter(|r| r.overlap(before) > 0).max_by_key(|r| r.overlap(before))?;
    let floating = panel_frame(window)?;
    let (mut panel, mut target) = area.split(left, width)?;
    let handle = window.clone();
    loop {
        if GENERATION.load(SeqCst) != generation {
            return None;
        }
        let moved = set_panel(window, panel);
        sleep(Duration::from_millis(32));
        if !moved || panel_frame(window) != Some(panel) {
            set_panel(window, floating);
            return None;
        }

        let mut slot = PAIR.lock().unwrap_or_else(|e| e.into_inner());
        let ready = slot.is_none() && GENERATION.load(SeqCst) == generation
            && peer.frame() == Some(before)
            && Owned::focused().is_some_and(|now| unsafe { CFEqual(peer.0, now.0) != 0 });
        if ready && peer.place(target) && GENERATION.load(SeqCst) == generation {
            *slot = Some(Pair { peer, before, placed: target, window: handle, floating, panel });
            ACTIVE.store(true, SeqCst);
            return Some(());
        }
        // A rejected size can still leave a partially changed frame.
        let rolled_back = ready && peer.place(before);
        drop(slot);
        set_panel(window, floating);
        if !rolled_back || panel.2 <= 360 {
            return None;
        }
        (panel, target) = area.split(left, 360)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_preserves_negative_origins_and_menu_bar() {
        let area = Rect(-1440, 25, 1440, 820);
        assert_eq!(area.split(true, 450), Some((
            Rect(-1440, 25, 450, 820), Rect(-990, 25, 990, 820)
        )));
        assert_eq!(area.split(false, 720), Some((
            Rect(-648, 25, 648, 820), Rect(-1440, 25, 792, 820)
        )));
        assert_eq!(area.overlap(Rect(-100, 25, 300, 400)), 40000);
    }

    #[test]
    fn refuses_tiny_displays_and_limits_width() {
        assert!(Rect(0, 0, 799, 900).split(true, 400).is_none());
        assert!(Rect(0, 0, 900, 319).split(false, 400).is_none());
        let area = Rect(0, 0, 1920, 900);
        assert_eq!(area.split(true, -1).unwrap().0.2, 360);
        assert_eq!(area.split(false, i32::MAX).unwrap().0.2, 720);
    }

    #[test]
    fn stores_are_stable_and_separate() {
        assert_eq!(store_id("alice", false), [47, 21, 50, 168, 247, 185, 200, 72, 8, 84, 119, 88, 218, 71, 150, 109]);
        assert_ne!(store_id("alice", false), store_id("bob", false));
        assert_ne!(store_id("alice", false), store_id("alice", true));
    }
}
