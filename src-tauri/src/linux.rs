//! Best-effort X11 pairing. Never hold the state lock across GTK calls.
use std::{
    env,
    path::PathBuf,
    process::{Command, Stdio},
    sync::Mutex,
    thread::sleep,
    time::{Duration, Instant},
};
use tauri::{webview::WebviewBuilder, PhysicalPosition, PhysicalSize, Window, Wry};

pub fn profile(
    builder: WebviewBuilder<Wry>,
    directory: PathBuf,
    _account: &str,
    _demo: bool,
) -> WebviewBuilder<Wry> {
    // The caller already selects the account or demo directory, also used for deletion.
    builder.data_directory(directory)
}

fn x11(session: &str, wayland: bool, display: bool) -> bool {
    display && !wayland && (session.is_empty() || session.eq_ignore_ascii_case("x11"))
}

// Only small, fixed queries. Bound waits even if the X server stops responding.
fn run(program: &str, args: &[&str]) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn().ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                let out = child.wait_with_output().ok()?;
                return Some(String::from_utf8_lossy(&out.stdout).into_owned());
            }
            Ok(Some(_)) => return None,
            Ok(None) if start.elapsed() < Duration::from_millis(400) => {
                sleep(Duration::from_millis(3));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn foreground() -> Option<String> {
    let out = run("xprop", &["-root", "_NET_ACTIVE_WINDOW"])?;
    let id = u32::from_str_radix(out.split_whitespace().last()?.strip_prefix("0x")?, 16).ok()?;
    (id != 0).then(|| format!("0x{id:x}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect { x: i32, y: i32, w: i32, h: i32 }

impl Rect {
    fn panel(window: &Window) -> Option<Self> {
        let p = window.outer_position().ok()?;
        let s = window.inner_size().ok()?;
        Some(Self { x: p.x, y: p.y, w: s.width.try_into().ok()?, h: s.height.try_into().ok()? })
    }

    fn apply(self, window: &Window) -> bool {
        window.set_size(PhysicalSize::new(self.w as u32, self.h as u32)).is_ok()
            && window.set_position(PhysicalPosition::new(self.x, self.y)).is_ok()
    }

    fn near(self, other: Self) -> bool {
        self.x.abs_diff(other.x) <= 2 && self.y.abs_diff(other.y) <= 2
            && self.w.abs_diff(other.w) <= 2 && self.h.abs_diff(other.h) <= 2
    }
}

fn split(area: Rect, side: &str, width: i32, scale: f64) -> Option<(Rect, Rect)> {
    let min = (360.0 * scale).ceil() as i32;
    let w = ((width.clamp(360, 720) as f64 * scale).round() as i32)
        .max(min).min(area.w * 45 / 100);
    if w < min || area.h < (320.0 * scale).ceil() as i32 { return None; }
    let mut bar = Rect { w, ..area };
    let mut peer = Rect { w: area.w - w, ..area };
    match side {
        "left" => peer.x += w,
        "right" => bar.x += peer.w,
        _ => return None,
    }
    Some((bar, peer))
}

fn geometry(out: &str) -> Option<Rect> {
    let field = |key: &str| out.lines().find_map(|s| s.trim().strip_prefix(key)).map(str::trim);
    if field("Map State:")? != "IsViewable" { return None; }
    let r = Rect {
        x: field("Absolute upper-left X:")?.parse().ok()?,
        y: field("Absolute upper-left Y:")?.parse().ok()?,
        w: field("Width:")?.parse().ok()?,
        h: field("Height:")?.parse().ok()?,
    };
    (r.w > 0 && r.h > 0).then_some(r)
}

fn bounds(id: &str) -> Option<Rect> {
    geometry(&run("xwininfo", &["-id", id, "-stats"])?)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Props {
    pid: u32,
    maximized: [bool; 2],
    frame: [i32; 4],
}

fn properties(out: &str) -> Option<Props> {
    let value = |key: &str| out.lines().find_map(|s| s.strip_prefix(key)?.strip_prefix(" = "));
    let pid = value("_NET_WM_PID(CARDINAL)")?.trim().parse().ok()?;
    let kind = value("_NET_WM_WINDOW_TYPE(ATOM)")?.split(',').next()?.trim();
    let allowed = value("_NET_WM_ALLOWED_ACTIONS(ATOM)")?;
    let state = value("_NET_WM_STATE(ATOM)").unwrap_or("");
    let has = |list: &str, atom: &str| list.split(',').any(|s| s.trim() == atom);
    if pid == 0 || pid == std::process::id() || kind != "_NET_WM_WINDOW_TYPE_NORMAL"
        || !has(allowed, "_NET_WM_ACTION_RESIZE") || !has(allowed, "_NET_WM_ACTION_MOVE")
        || ["_NET_WM_STATE_FULLSCREEN", "_NET_WM_STATE_HIDDEN", "_NET_WM_STATE_SHADED",
            "_NET_WM_STATE_MODAL"].iter().any(|s| has(state, s))
    { return None; }
    let mut frame = [0; 4];
    if let Some(raw) = value("_NET_FRAME_EXTENTS(CARDINAL)") {
        let mut parts = raw.split(',');
        for n in &mut frame {
            *n = parts.next()?.trim().parse().ok()?;
            if !(0..=512).contains(&*n) { return None; }
        }
    }
    Some(Props {
        pid, frame,
        maximized: [has(state, "_NET_WM_STATE_MAXIMIZED_HORZ"),
                    has(state, "_NET_WM_STATE_MAXIMIZED_VERT")],
    })
}

fn inspect(id: &str) -> Option<Props> {
    properties(&run("xprop", &["-id", id, "_NET_WM_PID", "_NET_WM_WINDOW_TYPE",
        "_NET_WM_ALLOWED_ACTIONS", "_NET_WM_STATE", "_NET_FRAME_EXTENTS"])?)
}

fn maximize(id: &str, axes: [bool; 2], action: &str) -> bool {
    let atoms = match axes {
        [true, true] => "maximized_horz,maximized_vert",
        [true, false] => "maximized_horz",
        [false, true] => "maximized_vert",
        _ => return true,
    };
    run("wmctrl", &["-i", "-r", id, "-b", &format!("{action},{atoms}")]).is_some()
}

const NORMAL: [bool; 2] = [false; 2];
const TICK: Duration = Duration::from_millis(25);

fn normal(id: &str, pid: u32) -> Option<Props> {
    inspect(id).filter(|p| p.pid == pid && p.maximized == NORMAL)
}

fn unmaximize(id: &str, initial: Props) -> Option<Props> {
    if initial.maximized == NORMAL { return Some(initial); }
    maximize(id, initial.maximized, "remove").then_some(())?;
    for _ in 0..8 {
        sleep(TICK);
        if let Some(p) = normal(id, initial.pid) { return Some(p); }
    }
    None
}

// xwininfo reports client coordinates. Most WMs place the frame origin,
// but some interpret gravity differently. Correct once using measured error.
fn place(id: &str, p: Props, goal: Rect) -> Option<Rect> {
    let [l, _, t, _] = p.frame;
    let (mut x, mut y) = (goal.x - l, goal.y - t);
    for _ in 0..2 {
        normal(id, p.pid)?;
        if x == -1 || y == -1 { return None; } // wmctrl's unchanged sentinel
        let spec = format!("0,{x},{y},{},{}", goal.w, goal.h);
        run("wmctrl", &["-i", "-r", id, "-e", &spec])?;
        let mut last = None;
        for _ in 0..5 {
            sleep(TICK);
            let actual = bounds(id)?;
            if actual.near(goal) && last == Some(actual) {
                normal(id, p.pid)?;
                return Some(actual);
            }
            last = Some(actual);
        }
        let actual = last?;
        x += goal.x - actual.x;
        y += goal.y - actual.y;
    }
    None
}

struct Peer {
    id: String,
    initial: Props,
    // Capture the WM's saved floating geometry *after* leaving maximized mode.
    floating: Option<Rect>,
}

impl Peer {
    fn attach(&mut self, area: Rect) -> Option<Rect> {
        let p = unmaximize(&self.id, self.initial)?;
        sleep(TICK);
        let before = bounds(&self.id)?;
        if self.initial.maximized != NORMAL {
            sleep(TICK);
            if bounds(&self.id)? != before { return None; }
        }
        if foreground()? != self.id { return None; }
        let [l, r, t, b] = p.frame;
        let goal = Rect { x: area.x + l, y: area.y + t, w: area.w - l - r, h: area.h - t - b };
        if goal.w <= 0 || goal.h <= 0 { return None; }
        self.floating = Some(before);
        place(&self.id, p, goal)
    }

    fn undo(&self, placed: Option<Rect>) {
        let Some(p) = inspect(&self.id) else { return };
        if p.pid != self.initial.pid { return; }
        if let Some(expected) = placed {
            // Never undo a subsequent manual move, resize or maximize.
            if p.maximized != NORMAL || bounds(&self.id) != Some(expected) { return; }
        }
        if let Some(before) = self.floating {
            if p.maximized != NORMAL { return; }
            if bounds(&self.id) != Some(before) {
                let _ = place(&self.id, p, before);
            }
        }
        if self.initial.maximized != NORMAL
            && inspect(&self.id).is_some_and(|now| now.pid == p.pid)
        {
            maximize(&self.id, self.initial.maximized, "add");
        }
    }
}

struct Pair {
    peer: Peer,
    placed: Rect,
    window: Window,
    original: Rect,
    bar: Rect,
}

impl Pair {
    fn prepare(window: &Window, side: &str, width: i32) -> Option<Self> {
        let id = foreground()?;
        let initial = inspect(&id)?;
        let r = bounds(&id)?;
        let monitor = window.monitor_from_point(
            (r.x + r.w / 2) as f64, (r.y + r.h / 2) as f64,
        ).ok()??;
        let work = monitor.work_area();
        let area = Rect {
            x: work.position.x, y: work.position.y,
            w: work.size.width.try_into().ok()?, h: work.size.height.try_into().ok()?,
        };
        let (bar, target) = split(area, side, width, monitor.scale_factor())?;
        let original = Rect::panel(window)?;
        if foreground()? != id || inspect(&id)? != initial { return None; }
        let mut peer = Peer { id, initial, floating: None };
        let Some(placed) = peer.attach(target) else {
            peer.undo(None);
            return None;
        };
        if !bar.apply(window) || bounds(&peer.id) != Some(placed)
            || normal(&peer.id, initial.pid).is_none()
        {
            original.apply(window);
            peer.undo(Some(placed));
            return None;
        }
        Some(Self { peer, placed, window: window.clone(), original, bar })
    }

    fn release(self, cancelled: bool) {
        self.peer.undo(Some(self.placed));
        if cancelled || Rect::panel(&self.window).map_or(true, |r| r.near(self.bar)) {
            self.original.apply(&self.window);
        }
    }
}

enum State { Idle, Preparing, Cancelled, Paired(Box<Pair>), Restoring }
static STATE: Mutex<State> = Mutex::new(State::Idle);

pub fn active() -> bool {
    matches!(*STATE.lock().unwrap(), State::Paired(_))
}

pub fn dock(window: &Window, side: &str, width: i32) -> bool {
    if window.label() != crate::shell::side_owner() || !x11(
        &env::var("XDG_SESSION_TYPE").unwrap_or_default(),
        env::var_os("WAYLAND_DISPLAY").is_some(),
        env::var_os("DISPLAY").is_some_and(|s| !s.is_empty()),
    ) { return false; }
    {
        let mut state = STATE.lock().unwrap();
        match *state {
            State::Idle => *state = State::Preparing,
            State::Paired(_) => return true,
            _ => return false,
        }
    }
    let pair = Pair::prepare(window, side, width);
    let mut state = STATE.lock().unwrap();
    if let Some(pair) = pair {
        if matches!(*state, State::Preparing) {
            *state = State::Paired(Box::new(pair));
            return true;
        }
        drop(state);
        pair.release(true);
        state = STATE.lock().unwrap();
    }
    *state = State::Idle;
    false
}

pub fn restore() {
    let mut state = STATE.lock().unwrap();
    match *state {
        State::Preparing => *state = State::Cancelled,
        State::Paired(_) => {
            let State::Paired(pair) = std::mem::replace(&mut *state, State::Restoring) else {
                unreachable!()
            };
            drop(state);
            pair.release(false);
            *STATE.lock().unwrap() = State::Idle;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hide_during_preparation_cancels_without_waiting_for_gtk() {
        *STATE.lock().unwrap() = State::Preparing;
        restore();
        restore();
        assert!(matches!(*STATE.lock().unwrap(), State::Cancelled));
        assert!(!active());
        *STATE.lock().unwrap() = State::Idle;
        restore();
        assert!(matches!(*STATE.lock().unwrap(), State::Idle));
    }

    #[test]
    fn rejects_xwayland_even_with_display() {
        assert!(!x11("wayland", false, true));
        assert!(!x11("", true, true));
        assert!(!x11("x11", false, false));
        assert!(x11("x11", false, true));
    }

    #[test]
    fn scales_and_caps_on_offset_monitor() {
        let area = Rect { x: -1920, y: 32, w: 1920, h: 1048 };
        let (left, peer) = split(area, "left", 400, 2.0).unwrap();
        assert_eq!(left.w, 800);
        assert_eq!(peer, Rect { x: -1120, w: 1120, ..area });
        let (right, _) = split(area, "right", 720, 2.0).unwrap();
        assert_eq!(right.x, -864);
        assert!(split(Rect { w: 799, ..area }, "left", 400, 1.0).is_none());
        assert!(split(area, "bottom", 400, 1.0).is_none());
    }

    #[test]
    fn measures_absolute_visible_client_and_rejects_ignored_resize() {
        let out = " Absolute upper-left X: -55\n Absolute upper-left Y: 40\n Relative upper-left X: 2\n Width: 900\n Height: 800\n Map State: IsViewable";
        let r = geometry(out).unwrap();
        assert_eq!(r, Rect { x: -55, y: 40, w: 900, h: 800 });
        assert!(!r.near(Rect { w: 810, ..r }));
        assert!(!r.near(Rect { h: 770, ..r }));
        assert!(geometry(&out.replace("IsViewable", "IsUnMapped")).is_none());
    }

    #[test]
    fn parses_partial_maximization_and_filters_unsafe_peers() {
        let out = "_NET_WM_PID(CARDINAL) = 40000000
_NET_WM_WINDOW_TYPE(ATOM) = _NET_WM_WINDOW_TYPE_NORMAL
_NET_WM_ALLOWED_ACTIONS(ATOM) = _NET_WM_ACTION_MOVE, _NET_WM_ACTION_RESIZE
_NET_WM_STATE(ATOM) = _NET_WM_STATE_MAXIMIZED_VERT, _NET_WM_STATE_FOCUSED
_NET_FRAME_EXTENTS(CARDINAL) = 4, 4, 29, 4";
        let p = properties(out).unwrap();
        assert_eq!(p.maximized, [false, true]);
        assert_eq!(p.frame, [4, 4, 29, 4]);
        for (from, to) in [("NORMAL", "DIALOG"), ("FOCUSED", "FULLSCREEN"), ("RESIZE", "CLOSE")] {
            assert!(properties(&out.replace(from, to)).is_none());
        }
        assert!(properties(&out.replace("40000000", &std::process::id().to_string())).is_none());
    }
}
