//! Store titles only with private conversation routes. Load views on selection.
use super::{diagnostics, private_url, Session, State, Tab};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

impl Tab {
    pub(super) fn initial_route(&self) -> Option<String> {
        private_url(self.initial.as_deref()?.parse().ok()?)
    }
}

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
            let title = super::browser::title(&t.id)
                .or_else(|| t.restored_title.clone().filter(|_|t.initial_route().as_ref()==Some(&url)));
            Some(json!({"account":t.account,"url":url,"title":title,"companion":t.companion,"active":active}))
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
            if let Some(tab)=self.tabs.last_mut() {
                tab.restored_title=row["title"].as_str().map(str::trim)
                    .filter(|s|!s.is_empty()).map(|s|s.chars().take(100).collect());
            }
            if let Some(i) = row["active"].as_u64().filter(|&i| i < 3 && (i==0)==(group==0)) {
                selected[i as usize] = self.selected[group].clone();
            }
        }
        self.selected = selected;
    }
}

#[cfg(windows)]
fn protect(bytes:&[u8],encrypt:bool)->Result<Vec<u8>,String>{
    use windows_sys::Win32::{Foundation::LocalFree,Security::Cryptography::*};
    use std::ptr::{null,null_mut};
    let input=CRYPT_INTEGER_BLOB{cbData:bytes.len().try_into().map_err(|_|"Session too large")?,pbData:bytes.as_ptr() as *mut u8};
    let mut output=CRYPT_INTEGER_BLOB::default();
    unsafe{
        let ok=if encrypt{
            CryptProtectData(&input,null(),null(),null(),null(),CRYPTPROTECT_UI_FORBIDDEN,&mut output)
        }else{
            CryptUnprotectData(&input,null_mut(),null(),null(),null(),CRYPTPROTECT_UI_FORBIDDEN,&mut output)
        };
        if ok==0 || output.pbData.is_null(){return Err("Windows could not protect or open session data".into())}
        let result=std::slice::from_raw_parts(output.pbData,output.cbData as usize).to_vec();
        LocalFree(output.pbData.cast());
        Ok(result)
    }
}
#[cfg(windows)]
#[test]
fn session_protection_round_trip(){
    let plain=br#"[{"url":"fixture"}]"#;
    let encrypted=protect(plain,true).unwrap();
    assert_ne!(encrypted,plain);
    assert_eq!(protect(&encrypted,false).unwrap(),plain);
}
pub fn load(app:&AppHandle, s:&mut Session) {
    if *diagnostics::DEMO || s.prefs["restore"] == false {return}
    let Ok(dir) = app.path().app_config_dir() else {return};
    let path=dir.join("tabs.json");
    let Ok(bytes)=std::fs::read(&path) else{return};
    #[cfg(windows)]
    let bytes=if bytes.first()==Some(&b'['){
        // Upgrade the legacy JSON before any WebView starts.
        let tmp=dir.join("tabs.tmp");
        let migrated=protect(&bytes,true).ok().and_then(|sealed|
            std::fs::write(&tmp,sealed).and_then(|_|std::fs::rename(&tmp,&path)).ok());
        if migrated.is_none(){return}
        bytes
    }else{
        let Ok(clear)=protect(&bytes,false) else{return};
        clear
    };
    if let Ok(rows)=serde_json::from_slice(&bytes){s.restore(rows)}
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
        Some(view) => match view.url() {
            Ok(url) if url.as_str()!="about:blank" => Some(url.into()),
            _ => tab.initial.clone(),
        },
        None => tab.initial.clone(),
    });
    let bytes = serde_json::to_vec(&rows).map_err(|e|e.to_string())?;
    let stored=std::fs::read(&path).ok();
    #[cfg(windows)]
    let stored=stored.and_then(|data|protect(&data,false).ok());
    if stored.as_ref()==Some(&bytes){return Ok(())}
    #[cfg(windows)]
    let bytes=protect(&bytes,true)?;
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
    s.tabs[0].restored_title=Some("Trip notes".into());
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
    assert_eq!(restored.tabs.len(),3);
    assert_eq!(restored.tabs[0].restored_title.as_deref(),Some("Trip notes"));
    assert_eq!(restored.entries(|t|t.initial.clone())[0]["title"],"Trip notes");
    assert_eq!(restored.entries(|_|Some("https://chatgpt.com/c/other".into()))[0]["title"],Value::Null);
    assert_eq!(restored.tabs[0].id,restored.selected[0]);
}
