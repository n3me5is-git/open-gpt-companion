use super::*;
use std::sync::{mpsc, Arc, Weak};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, NavigationCompletedEventHandler, ClearBrowsingDataCompletedHandler,
    Microsoft::Web::WebView2::Win32::*, PermissionRequestedEventHandler,
};
use windows_core::Interface;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyState;

type Bindings = Mutex<Vec<(String, String)>>;
static MAP: LazyLock<Mutex<HashMap<String, Weak<Bindings>>>> = LazyLock::new(Default::default);

fn normalize(key: &str) -> String {
    let key = key
        .to_ascii_lowercase()
        .replace("commandorcontrol", "ctrl")
        .replace("cmdorctrl", "ctrl")
        .replace("control", "ctrl")
        .replace("meta", "super")
        .replace("windows", "super");
    let mut parts: Vec<_> = key
        .split('+')
        .map(str::trim)
        .map(|p| {
            if p.len() == 4 && p.starts_with("key") {
                &p[3..]
            } else {
                p
            }
        })
        .collect();
    parts.sort_unstable();
    parts.join("+")
}
pub(super) fn configure(v: &Webview, s: &Value) {
    let Some(bindings) = MAP.lock().unwrap().get(v.label()).and_then(Weak::upgrade) else {
        return;
    };
    *bindings.lock().unwrap() = [
        "new",
        "chat",
        "temp",
        "close",
        "next",
        "previous",
        "delete",
        "reload",
        "settings",
        "pin",
        "hide",
        "maximize",
        "codex",
        "reference",
        "main",
        "first",
        "second",
    ]
    .into_iter()
    .filter_map(|a| {
        s["shortcuts"][a]
            .as_str()
            .filter(|k| !k.is_empty())
            .map(|k| (normalize(k), a.to_owned()))
    })
    .collect();
}
pub(super) fn dispatch(app: &AppHandle, id: &str, action: &str) {
    let (a, key, cmd) = (app.clone(), id.to_owned(), action.to_owned());
    tauri::async_runtime::spawn_blocking(move || {
        let Some(v) = a.get_webview(&key) else { return };
        let w = v.window();
        if !w.is_focused().unwrap_or(false) {
            return;
        }
        let win = w.label();
        let Ok(state) = crate::run(&a, win, "state", json!({})) else {
            return;
        };
        if state["active"].as_str() != Some(key.as_str()) {
            return;
        }
        if cmd == "settings" {
            let _ = a.emit_to(win, "open-settings", "general");
            return;
        }
        if let Err(e) = crate::run(&a, win, &cmd, json!({"id":key})) {
            let _ = a.emit_to(win, "shell-error", e);
        }
    });
}
fn chord(key: u32) -> String {
    let name = match key {
        48..=57 | 65..=90 => (key as u8 as char).to_string(),
        112..=135 => format!("F{}", key - 111),
        n => match n {
            8 => "Backspace",
            9 => "Tab",
            13 => "Enter",
            27 => "Escape",
            32 => "Space",
            33 => "PageUp",
            34 => "PageDown",
            35 => "End",
            36 => "Home",
            37 => "ArrowLeft",
            38 => "ArrowUp",
            39 => "ArrowRight",
            40 => "ArrowDown",
            45 => "Insert",
            46 => "Delete",
            186 => ";",
            187 => "=",
            188 => ",",
            189 => "-",
            190 => ".",
            191 => "/",
            192 => "`",
            219 => "[",
            220 => "\\",
            221 => "]",
            222 => "'",
            _ => return String::new(),
        }
        .to_owned(),
    };
    let down = |n| unsafe { GetKeyState(n) < 0 };
    if down(165) && down(17) {
        return String::new();
    } // AltGr
    let mut keys = vec![name.as_str()];
    if down(17) {
        keys.push("Ctrl")
    }
    if down(16) {
        keys.push("Shift")
    }
    if down(18) {
        keys.push("Alt")
    }
    if down(91) || down(92) {
        keys.push("Super")
    }
    normalize(&keys.join("+"))
}
// The controller owns the handlers. Never hold a reference to the controller in a handler.
pub(super) fn attach(v: &Webview) -> Result {
    let app = v.app_handle().clone();
    let id = v.label().to_owned();
    let window_label=v.window().label().to_owned();
    let bindings = Arc::new(Bindings::default());
    {
        let mut map = MAP.lock().unwrap();
        map.retain(|_, b| b.strong_count() > 0);
        map.insert(id.clone(), Arc::downgrade(&bindings));
    }
    let (tx, rx) = mpsc::channel();
    v.with_webview(move |platform| unsafe {
        let controller = platform.controller();
        let install = || -> windows_core::Result<()> {
            let mut token = 0;
            controller.CoreWebView2()?.Settings()?.SetAreDefaultContextMenusEnabled(false)?;
            controller.CoreWebView2()?.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |_,args|{
                    if let Some(args)=args{
                        let mut success=Default::default();
                        args.IsSuccess(&mut success)?;
                        let event=if let Ok(details)=args.cast::<ICoreWebView2NavigationCompletedEventArgs2>(){
                            let mut code=0;
                            let _=details.HttpStatusCode(&mut code);
                            match code {
                                401|403=>"nav-denied",
                                429=>"nav-rate-limit",
                                400..=499=>"nav-client-error",
                                500..=599=>"nav-server-error",
                                _=>"nav-finished",
                            }
                        }else{"nav-finished"};
                        crate::diagnostics::record(&window_label,event,success.as_bool()&&event=="nav-finished",0);
                    }
                    Ok(())
                })),&mut token,
            )?;
            controller.add_AcceleratorKeyPressed(
                &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                    args.PhysicalKeyStatus(&mut status)?;
                    if status.IsKeyReleased.as_bool() {
                        return Ok(());
                    }
                    let mut key = 0;
                    args.VirtualKey(&mut key)?;
                    let k = chord(key);
                    let action = bindings
                        .lock()
                        .unwrap()
                        .iter()
                        .find(|(b, _)| b == &k)
                        .map(|(_, a)| a.clone());
                    if let Some(cmd) = action {
                        args.SetHandled(true)?;
                        if !status.WasKeyDown.as_bool() {
                            dispatch(&app, &id, &cmd)
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            // Retain WebView2's native consent prompt on ChatGPT only.
            controller.CoreWebView2()?.add_PermissionRequested(
                &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                        args.PermissionKind(&mut kind)?;
                        if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA
                            || kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                        {
                            let mut raw = windows_core::PWSTR::null();
                            args.Uri(&mut raw)?;
                            let source = webview2_com::take_pwstr(raw);
                            if !Url::parse(&source).is_ok_and(|u| chat(&u)) {
                                args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            Ok(())
        };
        let _ = tx.send(install().map_err(err));
    })
    .map_err(err)?;
    rx.recv_timeout(std::time::Duration::from_secs(8))
        .map_err(err)?
}
pub(super) fn memory(v:&Webview, low:bool) {
    let win=v.window().label().to_string();
    let _=v.with_webview(move |platform| unsafe {
        let result=platform.controller().CoreWebView2()
            .and_then(|view| view.cast::<ICoreWebView2_19>())
            .and_then(|view| view.SetMemoryUsageTargetLevel(if low {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL }));
        crate::diagnostics::record(&win,if low {"memory-low"}else{"memory-normal"},result.is_ok(),0);
    });
}

pub(super) fn navigate(v:&Webview, back:bool)->Result<bool>{
    let (tx,rx)=mpsc::channel();
    v.with_webview(move |platform| unsafe {
        let op=||->windows_core::Result<bool>{
            let view=platform.controller().CoreWebView2()?;
            let mut can=windows_core::BOOL::default();
            if back {view.CanGoBack(&mut can)?} else {view.CanGoForward(&mut can)?}
            if !can.as_bool(){return Ok(false)}
            if back {view.GoBack()?} else {view.GoForward()?}
            Ok(true)
        };
        let _=tx.send(op().map_err(err));
    }).map_err(err)?;
    rx.recv_timeout(std::time::Duration::from_secs(3)).map_err(err)?
}

fn google_domain(domain:&str)->bool{
    // Sorted suffixes of the 187 Google domains at https://www.google.com/supported_domains
    // Keep this offline. A network response must never grant cookie deletion access.
    const SUFFIXES:&[&str]=&[
        "ad","ae","al","am","as","at","az","ba","be","bf","bg","bi",
        "bj","bs","bt","by","ca","cat","cd","cf","cg","ch","ci","cl",
        "cm","cn","co.ao","co.bw","co.ck","co.cr","co.id","co.il","co.in","co.jp","co.ke","co.kr",
        "co.ls","co.ma","co.mz","co.nz","co.th","co.tz","co.ug","co.uk","co.uz","co.ve","co.vi","co.za",
        "co.zm","co.zw","com","com.af","com.ag","com.ar","com.au","com.bd","com.bh","com.bn","com.bo","com.br",
        "com.bz","com.co","com.cu","com.cy","com.do","com.ec","com.eg","com.et","com.fj","com.gh","com.gi","com.gt",
        "com.hk","com.jm","com.kh","com.kw","com.lb","com.ly","com.mm","com.mt","com.mx","com.my","com.na","com.ng",
        "com.ni","com.np","com.om","com.pa","com.pe","com.pg","com.ph","com.pk","com.pr","com.py","com.qa","com.sa",
        "com.sb","com.sg","com.sl","com.sv","com.tj","com.tr","com.tw","com.ua","com.uy","com.vc","com.vn","cv",
        "cz","de","dj","dk","dm","dz","ee","es","fi","fm","fr","ga",
        "ge","gg","gl","gm","gr","gy","hn","hr","ht","hu","ie","im",
        "iq","is","it","je","jo","kg","ki","kz","la","li","lk","lt",
        "lu","lv","md","me","mg","mk","ml","mn","mu","mv","mw","ne",
        "nl","no","nr","nu","pl","pn","ps","pt","ro","rs","ru","rw",
        "sc","se","sh","si","sk","sm","sn","so","sr","st","td","tg",
        "tl","tm","tn","to","tt","vu","ws",
    ];
    let host=domain.trim_matches('.').to_ascii_lowercase();
    let Some((prefix,suffix))=host.rsplit_once("google.") else{return false};
    (prefix.is_empty() || prefix.ends_with('.')) && SUFFIXES.binary_search(&suffix).is_ok()
}

#[test]
fn google_filter_preserves_chat_and_similar_names(){
    for d in [".google.com","accounts.google.com","accounts.google.it",".google.co.uk","accounts.google.co.jp","GOOGLE.COM.BR",".google.com.au","www.google.cat","google.ad","google.ws"]{assert!(google_domain(d))}
    for d in ["chatgpt.com","auth.openai.com","google.com.example.org","notgoogle.com","fakegoogle.co.uk","google.example","google.com.evil","google.co.uk.invalid","youtube.com"]{assert!(!google_domain(d))}
}

pub(super) fn clear(v: &Webview, data: DataKind) -> Result {
    let (tx, rx) = mpsc::channel();
    v.with_webview(move |platform| unsafe {
        let kind = match data {
            DataKind::Google => {
                // Only inspect domain metadata. Never read or serialize cookie values.
                let done=tx.clone();
                let start=|| -> windows_core::Result<()> {
                    let manager=platform.controller().CoreWebView2()?.cast::<ICoreWebView2_2>()?.CookieManager()?;
                    let remove=manager.clone();
                    manager.GetCookies(windows_core::PCWSTR::null(),&webview2_com::GetCookiesCompletedHandler::create(Box::new(move |status,list|{
                        let clear=|| -> Result {
                            status.map_err(err)?;
                            let list=list.ok_or("Cookie list unavailable")?;
                            let mut count=0;
                            list.Count(&mut count).map_err(err)?;
                            for i in 0..count {
                                let item=list.GetValueAtIndex(i).map_err(err)?;
                                let mut domain=windows_core::PWSTR::null();
                                item.Domain(&mut domain).map_err(err)?;
                                if google_domain(&webview2_com::take_pwstr(domain)){
                                    remove.DeleteCookie(&item).map_err(err)?;
                                }
                            }
                            Ok(())
                        };
                        let _=done.send(clear());
                        Ok(())
                    })))
                };
                if let Err(e)=start(){let _=tx.send(Err(err(e)));}
                return;
            }
            DataKind::Cookies => COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES,
            DataKind::Cache => COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE,
            DataKind::LocalStorage => COREWEBVIEW2_BROWSING_DATA_KINDS_LOCAL_STORAGE,
        };
        let done = tx.clone();
        let op = || -> windows_core::Result<()> {
            platform
                .controller()
                .CoreWebView2()?
                .cast::<ICoreWebView2_13>()?
                .Profile()?
                .cast::<ICoreWebView2Profile2>()?
                .ClearBrowsingData(
                    kind,
                    &ClearBrowsingDataCompletedHandler::create(Box::new(move |result| {
                        let _ = done.send(result.map_err(err));
                        Ok(())
                    })),
                )
        };
        if let Err(e) = op() {
            let _ = tx.send(Err(err(e)));
        }
    })
    .map_err(err)?;
    rx.recv_timeout(std::time::Duration::from_secs(30))
        .map_err(err)?
}
