//! Bounded, opt-in telemetry kept entirely in process until the user exports a snapshot.
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};
use std::time::Instant;
use tauri::{AppHandle, Manager};

const LIMIT: usize = 96;
pub static SAFE: LazyLock<bool> = LazyLock::new(|| std::env::args_os().any(|a| a == "--safe-mode"));
pub static DEMO: LazyLock<bool> = LazyLock::new(|| std::env::args_os().any(|a| a == "--demo"));

struct Trace {
    start: Option<Instant>,
    events: VecDeque<Value>,
}
static TRACE: LazyLock<Mutex<Trace>> = LazyLock::new(|| Mutex::new(Trace {
    start: (*DEMO || std::env::args_os().any(|a| a == "--diagnostics")).then(Instant::now),
    events: VecDeque::new(),
}));

pub fn enabled() -> bool {
    TRACE.lock().unwrap().start.is_some()
}

pub fn reset(on: bool) {
    let mut trace = TRACE.lock().unwrap();
    trace.events.clear();
    trace.start = on.then(Instant::now);
}

// Accept only fixed action names. Never serialize arguments, errors, tab IDs or user strings.
fn permitted(win: &str, action: &str) -> bool {
    super::NAMES.contains(&win) && matches!(action,
        "nav-google" | "nav-auth" | "nav-return" | "nav-chat" | "nav-provider" | "nav-challenge" |
        "nav-other" | "auth-popup" | "other-popup" | "nav-denied" | "nav-rate-limit" |
        "nav-client-error" | "nav-server-error" | "nav-finished" | "switch-profile" | "reset-size" | "minimize" | "dock" |
        "new" | "temp" | "chat" | "select" | "next" | "previous" | "move" | "copy" |
        "close" | "pin" | "hide" | "shown" | "maximize" | "reload" | "settings" | "save" |
        "memory-low" | "memory-normal" | "back" | "forward" | "ready" | "toggle" | "focus" | "blur" | "transfer" | "global" | "tray" | "gesture")
}
pub fn record(win: &str, action: &str, ok: bool, ms: u128) {
    if !permitted(win,action) { return; }
    let mut trace = TRACE.lock().unwrap();
    let Some(start) = trace.start else {return};
    if trace.events.len() >= LIMIT { trace.events.pop_front(); }
    trace.events.push_back(json!({"at_ms":start.elapsed().as_millis(),"window":win,"action":action,"ok":ok,"duration_ms":ms}));
}

pub fn report(app: &AppHandle) -> Value {
    let windows: Vec<_> = super::NAMES.iter().filter_map(|&id| {
        let w = app.get_window(id)?;
        let size = w.inner_size().ok();
        Some(json!({
            "window":id, "visible":w.is_visible().ok(), "focused":w.is_focused().ok(),
            "width":size.map(|s|s.width), "height":size.map(|s|s.height),
            "scale":w.scale_factor().ok(), "tabs":w.webviews().len().saturating_sub(1)
        }))
    }).collect();
    let keys = super::shell::registered(app);
    let trace = TRACE.lock().unwrap();
    json!({"version":env!("CARGO_PKG_VERSION"),"demo":*DEMO,"recording":trace.start.is_some(),
       "hotkey_registered":keys,"windows":windows,"events":trace.events})
}

pub fn save(app: &AppHandle, report: &str) -> Result<(),String> {
    let dir = app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("diagnostics");
    std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    std::fs::write(dir.join("latest.json"),report).map_err(|e|e.to_string())?;
    open::that_detached(dir).map_err(|e|e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn trace_rejects_untrusted_labels() {
        assert!(super::permitted("first","move"));
        assert!(!super::permitted("account","move"));
        assert!(!super::permitted("second","https://chatgpt.com/c/fictional"));
        assert!(!super::permitted("main","state"));
        for value in ["Bearer synthetic-token","Cookie: test","profile@example.invalid","test.pdf","/c/fake","nav-google?code=fake"] {
            assert!(!super::permitted("main",value));
            assert!(!super::permitted(value,"new"));
        }
    }
}
