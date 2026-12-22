//! One process-wide schedule for all chat windows and tray-only sessions.
use serde_json::Value;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Manager};

const MINUTE: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Manual,
    Startup,
    Periodic(Duration),
}

fn mode(prefs: &Value) -> Mode {
    if prefs["checkUpdates"] != true {
        return Mode::Manual;
    }
    let hours = match prefs["updateHours"].as_u64() {
        Some(0) => return Mode::Startup,
        Some(n @ (1 | 6 | 12 | 24)) => n,
        _ => 6,
    };
    Mode::Periodic(Duration::from_secs(hours * 3600))
}

struct Plan {
    mode: Mode,
    startup: bool,
    last: Option<(SystemTime, bool)>,
    running: bool,
}

impl Plan {
    fn new(mode: Mode) -> Self {
        Self { mode, startup: mode != Mode::Manual, last: None, running: false }
    }

    // Wall time includes sleep. Bound the timer so an OS that pauses the
    // monotonic clock during suspend still notices a missed check on resume.
    fn wait(&self, now: SystemTime) -> Option<Duration> {
        if self.running || self.mode == Mode::Manual {
            return None;
        }
        if self.startup {
            return Some(Duration::ZERO);
        }
        let Mode::Periodic(period) = self.mode else { return None };
        let Some((last, ok)) = self.last else { return Some(Duration::ZERO) };
        let delay = if ok { period } else { MINUTE * 15 };
        let elapsed = now.duration_since(last).unwrap_or(delay);
        Some(delay.saturating_sub(elapsed).min(MINUTE))
    }

    fn finish(&mut self, now: SystemTime, ok: bool) {
        self.running = false;
        self.startup = false;
        self.last = Some((now, ok));
    }
}

struct Scheduler(Mutex<Plan>, Condvar);

pub fn start(app: &AppHandle, prefs: &Value) {
    if *crate::diagnostics::DEMO || !crate::update::supported() {
        return;
    }
    app.manage(Scheduler(Mutex::new(Plan::new(mode(prefs))), Condvar::new()));
    let app = app.clone();
    std::thread::spawn(move || {
        let scheduler = app.state::<Scheduler>();
        let mut plan = scheduler.0.lock().unwrap();
        loop {
            match plan.wait(SystemTime::now()) {
                None => plan = scheduler.1.wait(plan).unwrap(),
                Some(Duration::ZERO) => {
                    plan.running = true;
                    drop(plan);
                    let ok = crate::update::check(&app).is_ok();
                    plan = scheduler.0.lock().unwrap();
                    plan.finish(SystemTime::now(), ok);
                }
                Some(delay) => plan = scheduler.1.wait_timeout(plan, delay).unwrap().0,
            }
        }
    });
}

pub fn saved(app: &AppHandle, prefs: &Value) {
    if let Some(scheduler) = app.try_state::<Scheduler>() {
        let mut plan = scheduler.0.lock().unwrap();
        let next = mode(prefs);
        if plan.mode != next {
            plan.mode = next;
            plan.startup = false;
            scheduler.1.notify_one();
        }
    }
}

pub fn manual(app: &AppHandle) -> Result<(), String> {
    let scheduler = app.try_state::<Scheduler>().ok_or("Updates unavailable")?;
    {
        let mut plan = scheduler.0.lock().unwrap();
        if plan.running {
            return Err("Update busy".into());
        }
        plan.running = true;
    }
    let result = crate::update::check(app);
    scheduler.0.lock().unwrap().finish(SystemTime::now(), result.is_ok());
    scheduler.1.notify_one();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::UNIX_EPOCH as START;

    #[test]
    fn legacy_preferences_and_supported_intervals() {
        assert_eq!(mode(&json!({"checkUpdates":false})), Mode::Manual);
        for value in [Value::Null, json!(-1), json!(2), json!("1")] {
            assert_eq!(mode(&json!({"checkUpdates":true,"updateHours":value})),
                Mode::Periodic(Duration::from_secs(21600)));
        }
        assert_eq!(mode(&json!({"checkUpdates":true,"updateHours":0})), Mode::Startup);
    }

    #[test]
    fn resume_coalesces_missed_checks_and_counts_from_completion() {
        for hours in [1, 6, 12, 24] {
            let period = Duration::from_secs(hours * 3600);
            let mut p = Plan::new(mode(&json!({"checkUpdates":true,"updateHours":hours})));
            assert_eq!(p.wait(START), Some(Duration::ZERO));
            p.finish(START, true);
            assert_eq!(p.wait(START + period - MINUTE), Some(MINUTE));
            assert_eq!(p.wait(START + period), Some(Duration::ZERO));
            let resume = START + period * 4;
            assert_eq!(p.wait(resume), Some(Duration::ZERO));
            p.running = true;
            assert_eq!(p.wait(resume), None);
            p.finish(resume, true);
            assert_eq!(p.wait(resume), Some(MINUTE));
        }
    }

    #[test]
    fn manual_startup_reconfiguration_and_retry() {
        let mut p = Plan::new(Mode::Manual);
        assert_eq!(p.wait(START), None);
        let mut startup = Plan::new(Mode::Startup);
        assert_eq!(startup.wait(START), Some(Duration::ZERO));
        startup.finish(START, false);
        assert_eq!(startup.wait(START + MINUTE * 90), None);
        p.mode = Mode::Periodic(MINUTE * 360);
        assert_eq!(p.wait(START), Some(Duration::ZERO));
        p.finish(START, false);
        assert_eq!(p.wait(START + MINUTE * 14), Some(MINUTE));
        assert_eq!(p.wait(START + MINUTE * 15), Some(Duration::ZERO));
        p.finish(START, true);
        p.mode = Mode::Periodic(MINUTE * 60);
        assert_eq!(p.wait(START + MINUTE * 61), Some(Duration::ZERO));
        p.mode = Mode::Manual;
        assert_eq!(p.wait(START + MINUTE * 61), None);
    }
}
