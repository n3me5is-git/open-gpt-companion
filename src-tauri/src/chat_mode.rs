//! ChatGPT can change mode without a document load or a title event.
use crate::{i18n, private_url, Session, State, Tab};
use std::{collections::HashSet, sync::mpsc, time::Duration};
use tauri::{AppHandle, Emitter, Manager};
use url::Url;

impl Tab {
    pub fn fallback_title(&self, lang: usize, saved: bool) -> String {
        if let Some(n) = self.temporary_number.filter(|_| self.temporary) {
            format!("{} #{n}", i18n::tr(lang, "Temporary", "Temporanea"))
        } else if saved {
            i18n::tr(lang, "Chat", "Chat").into()
        } else {
            i18n::tr(lang, "New chat", "Nuova chat").into()
        }
    }
}

impl Session {
    pub fn next_temporary_number(&self) -> u64 {
        self.tabs.iter().filter(|tab| tab.temporary).count() as u64 + 1
    }

    // Preserve creation order even when users drag tabs or switch windows.
    pub fn compact_temporary_numbers(&mut self) {
        let mut numbers: Vec<_> = self.tabs.iter_mut()
            .filter_map(|tab| tab.temporary_number.as_mut()).collect();
        numbers.sort_unstable_by_key(|number| **number);
        for (index, number) in numbers.into_iter().enumerate() {
            *number = index as u64 + 1;
        }
    }

    fn observe_mode(&mut self, id: &str, temporary: bool, route: Option<String>) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {return false};
        let tab = &self.tabs[index];
        let changed = temporary != tab.temporary;
        if !changed && tab.initial_route() == route {return false}
        let number = if changed && temporary {
            Some(self.next_temporary_number())
        } else if temporary {
            self.tabs[index].temporary_number
        } else {
            None
        };
        let tab = &mut self.tabs[index];
        tab.temporary = temporary;
        tab.temporary_number = number;
        tab.initial = route;
        tab.restored_title = None;
        if changed && !temporary { self.compact_temporary_numbers(); }
        true
    }
}

fn chat_page(url: &Url) -> bool {
    if url.origin().ascii_serialization() != "https://chatgpt.com"
        || !url.username().is_empty() || url.password().is_some() {return false}
    let path: Vec<_> = url.path().trim_matches('/').split('/').collect();
    matches!(path.as_slice(), [""] | ["g", _] | ["c", _] | ["g", _, "c", _])
}

struct Wake(mpsc::SyncSender<String>);

pub fn notify(app: &AppHandle, id: &str) {
    if let Some(wake) = app.try_state::<Wake>() {
        let _ = wake.0.try_send(id.to_owned());
    }
}

fn observe(app: &AppHandle, id: &str) -> bool {
    let Some(view) = app.get_webview(id) else {return false};
    let Ok(url) = view.url() else {return false};
    if !chat_page(&url) {return false}
    let (tx, rx) = mpsc::channel();
    if view.eval_with_callback(include_str!("browser/chat_mode.js"), move |value| {
        let _ = tx.send(value);
    }).is_err() {return false}
    let Ok(raw) = rx.recv_timeout(Duration::from_millis(450)) else {return false};
    let temporary = match raw.as_str() {
        "true" => true,
        "false" => url.query_pairs().any(|(k,v)| k=="temporary-chat" && v!="false"),
        _ => return false,
    };
    let state = app.state::<State>();
    // Serialize with moves, profile changes and closes. Discard stale callbacks.
    let _guard = state.1.lock().unwrap();
    if view.url().ok().as_ref() != Some(&url) {return false}
    let route = if temporary {None} else {private_url(url)};
    let mut session = state.0.lock().unwrap();
    session.observe_mode(id, temporary, route)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_creation_order_and_close_gaps_across_windows() {
        let mut s = Session::default();
        for window in [0,1,2] {s.add(window,true,None)}
        let [main,first,second] = s.selected.clone();
        assert_eq!(s.tabs[0].fallback_title(0,false),"Temporary #1");
        assert_eq!(s.tabs[1].fallback_title(1,false),"Temporanea #2");
        assert_eq!(s.tabs[2].fallback_title(0,false),"Temporary #3");
        s.reorder(1,&second,&first).unwrap();
        assert_eq!(s.tabs.iter().find(|t|t.id==second).unwrap().temporary_number, Some(3));
        s.close_tab(0,&[true;3]);
        s.tabs.iter_mut().find(|t|t.id==second).unwrap().companion=false;
        assert!(!s.observe_mode(&second,true,None));
        assert_eq!(s.group(0).find(|t|t.id==second).unwrap().fallback_title(0,false),"Temporary #2");
        s.add(0,true,None);
        assert_eq!(s.tabs.last().unwrap().temporary_number,Some(3));
        assert!(!s.observe_mode(&main,true,None));
    }

    #[test]
    fn background_close_profile_removal_and_mode_changes_keep_numbers_dense() {
        let mut s=Session::default();
        s.prefs=serde_json::json!({"accounts":["A","B"],"account":"A"});
        for name in ["A","B","A","B"] {
            s.prefs["account"]=serde_json::json!(name);
            s.add(0,true,None);
        }
        let numbers=|s:&Session| s.tabs.iter().filter_map(|t|t.temporary_number).collect::<Vec<_>>();
        s.close_tab(1,&[true;3]);
        assert_eq!(numbers(&s),[1,2,3]);
        s.remove_profile("A").unwrap();
        assert_eq!(numbers(&s),[1]);
        let id=s.selected[0].clone();
        s.add(1,true,None);
        let other=s.selected[1].clone();
        assert!(s.observe_mode(&id,false,Some("https://chatgpt.com/c/example".into())));
        assert_eq!(numbers(&s),[1]);
        assert!(s.observe_mode(&other,false,None));
        assert!(numbers(&s).is_empty());
        assert!(s.observe_mode(&other,true,None));
        assert_eq!(numbers(&s),[1]);
    }

    #[test]
    fn in_page_switch_and_save_update_the_same_slot() {
        let mut s=Session::default();
        s.add(0,false,None);
        let id=s.selected[0].clone();
        assert!(s.observe_mode(&id,true,None));
        assert_eq!(s.tabs[0].fallback_title(0,false),"Temporary #1");
        assert!(s.observe_mode(&id,false,None));
        assert_eq!(s.tabs[0].fallback_title(0,false),"New chat");
        assert!(s.observe_mode(&id,true,None));
        let url=private_url("https://chatgpt.com/c/example?temporary-chat=false".parse().unwrap());
        assert!(s.observe_mode(&id,false,url));
        assert_eq!(s.tabs[0].initial.as_deref(),Some("https://chatgpt.com/c/example"));
        assert!(!s.tabs[0].temporary);
        assert_eq!(s.tabs[0].temporary_number,None);
        assert_eq!(s.selected[0],id);
        assert_eq!(s.tabs.len(),1);
        assert!(s.observe_mode(&id,true,None));
        assert!(s.tabs[0].initial.is_none());
    }

    #[test]
    fn keep_login_and_unrelated_pages_out_of_mode_detection() {
        for path in ["https://auth.openai.com/", "https://chatgpt.com/auth/login",
                     "https://chatgpt.com/share/example","https://chatgpt.com.example.org/"] {
            assert!(!chat_page(&path.parse().unwrap()));
        }
        for path in ["", "c/example", "g/example", "g/example/c/id"] {
            assert!(chat_page(&format!("https://chatgpt.com/{path}").parse().unwrap()));
        }
    }
}

pub fn start(app: &AppHandle) {
    if *crate::diagnostics::DEMO {return}
    let (tx, rx) = mpsc::sync_channel(32);
    app.manage(Wake(tx));
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            let mut ids = HashSet::new();
            if let Ok(id) = rx.recv_timeout(Duration::from_secs(1)) {
                ids.insert(id);
                std::thread::sleep(Duration::from_millis(70));
                ids.extend(rx.try_iter());
            } else {
                // In-page changes can leave both the URL and the title unchanged.
                let visible = crate::visibility(&app);
                let state = app.state::<State>();
                let session = state.0.lock().unwrap();
                for (i,id) in session.selected.iter().enumerate() {
                    if visible[i] && !session.panels[i] && !id.is_empty() {
                        ids.insert(id.clone());
                    }
                }
            }
            let mut changed = false;
            for id in ids {
                changed |= observe(&app, &id);
            }
            if changed {
                crate::session::changed(&app);
                let _ = app.emit("refresh", ());
            }
        }
    });
}
