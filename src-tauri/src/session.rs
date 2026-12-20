//! Store only private conversation routes. Rebuild views lazily on selection.
use super::{diagnostics, private_url, Session, State, Tab};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

impl Session {
    pub fn reorder(&mut self, i: usize, from: &str, to: &str) -> Result<(), String> {
        let find = |id: &str| self.tabs.iter()
            .position(|t| t.companion == (i != 0) && t.id == id)
            .ok_or_else(|| "Tab no longer available".to_string());
        let (a,b) = (find(from)?,find(to)?);
        let item = self.tabs.remove(a);
        self.tabs.insert(b,item);
        Ok(())
    }

    fn entries(&self, current: impl Fn(&Tab)->Option<String>) -> Vec<Value> {
        self.tabs.iter().filter(|t| !t.temporary).filter_map(|t| {
            let url = private_url(current(t)?.parse().ok()?)?;
            let active = self.selected.iter().position(|v| v == &t.id);
            Some(json!({"account":t.account,"url":url,"companion":t.companion,"active":active}))
        }).collect()
    }

    fn restore(&mut self, rows: Vec<Value>) {
        let mut selected = [String::new(),String::new(),String::new()];
        for row in rows {
            let Some(name) = row["account"].as_str() else {continue};
            if !self.prefs["accounts"].as_array().is_some_and(|a| a.contains(&row["account"])) {continue}
            let Some(url) = row["url"].as_str().and_then(|v|v.parse().ok()).and_then(private_url) else {continue};
            let group = usize::from(row["companion"] == true);
            self.add(group,false,Some((name.into(),url)));
            if let Some(i) = row["active"].as_u64().filter(|&i| i < 3 && (i==0)==(group==0)) {
                selected[i as usize] = self.selected[group].clone();
            }
        }
        self.selected = selected;
    }
}

pub fn load(app:&AppHandle, s:&mut Session) {
    if *diagnostics::DEMO || s.prefs["restore"] == false {return}
    let Ok(dir) = app.path().app_config_dir() else {return};
    if let Some(rows) = std::fs::read(dir.join("tabs.json")).ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok()) {
        s.restore(rows);
    }
}

pub fn save(app:&AppHandle, s:&Session) -> Result<(),String> {
    if *diagnostics::DEMO {return Ok(())}
    let dir = app.path().app_config_dir().map_err(|e|e.to_string())?;
    let path = dir.join("tabs.json");
    let tmp = dir.join("tabs.tmp");
    if s.prefs["restore"] == false {
        for file in [path,tmp] {
            if let Err(e) = std::fs::remove_file(file) {
                if e.kind()!=std::io::ErrorKind::NotFound {return Err(e.to_string())}
            }
        }
        return Ok(())
    }
    let rows = s.entries(|tab| match app.get_webview(&tab.id) {
        Some(view) => view.url().ok().map(String::from),
        None => tab.initial.clone(),
    });
    let bytes = serde_json::to_vec(&rows).map_err(|e|e.to_string())?;
    if std::fs::read(&path).ok().as_ref()==Some(&bytes) {return Ok(())}
    std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&tmp,bytes))
        .and_then(|_| std::fs::rename(tmp,path)).map_err(|e|e.to_string())
}

// Page callbacks run on the UI thread. Never wait for the command lock there.
pub fn changed(app:&AppHandle) {
    if *diagnostics::DEMO {return}
    use std::sync::atomic::{AtomicBool,Ordering};
    static QUEUED:AtomicBool=AtomicBool::new(false);
    if QUEUED.swap(true,Ordering::SeqCst) {return}
    let app=app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(std::time::Duration::from_millis(450));
        QUEUED.store(false,Ordering::SeqCst);
        {
            let Some(state)=app.try_state::<State>() else {return};
            let _guard=state.1.lock().unwrap();
            let s=state.0.lock().unwrap().clone();
            if save(&app,&s).is_err() {
                use tauri::Emitter;
                let _ = app.emit("shell-error", if s.prefs["language"]=="it" {
                    "Impossibile salvare le schede"
                } else {"Could not save the tab list"});
            }
        }
    });
}

#[test]
fn restores_groups_and_filters_sensitive_routes() {
    let prefs=json!({"accounts":["A","B"]});
    let mut s=Session{prefs:prefs.clone(),..Default::default()};
    for (i,name,path) in [(0,"A","c/main?q=s"),(1,"B","c/first"),(2,"A","c/second"),(0,"B","share/example"),(0,"A","c/t?temporary-chat=true")] {
        s.add(i,false,Some((name.into(),format!("https://chatgpt.com/{path}"))));
    }
    s.add(0,true,Some(("A".into(),"https://chatgpt.com/c/never".into())));
    let [main,first,second]=s.selected.clone();
    assert!(s.reorder(1,&first,&main).is_err());
    s.reorder(1,&second,&first).unwrap();
    let rows=s.entries(|t|t.initial.clone());
    assert_eq!(rows.len(),3);
    assert_eq!(rows[0]["url"],"https://chatgpt.com/c/main");
    let mut restored=Session{prefs,..Default::default()};
    restored.restore(rows);
    assert_eq!(restored.group(1).next().unwrap().account,"A");
    assert_eq!(restored.tabs[2].id,restored.selected[1]);
    assert_eq!(restored.tabs[1].id,restored.selected[2]);
    assert!(restored.selected[0].is_empty());
    restored.ensure(0);
    assert_eq!(restored.tabs[0].id,restored.selected[0]);
}
