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
    // All tabs for one account share this preference. ChatGPT's System mode follows it.
    let dark=s["dark"]==true;
    let _=v.with_webview(move |platform| unsafe {
        let result=platform.controller().CoreWebView2()
            .and_then(|view|view.cast::<ICoreWebView2_13>())
            .and_then(|view|view.Profile())
            .and_then(|profile|profile.SetPreferredColorScheme(if dark {
                COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK
            } else {
                COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT
            }));
        if result.is_err(){eprintln!("WebView2 color scheme unavailable")}
    });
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
        // The focused WebView2 child can own keyboard focus instead of the frame.
        if !w.hwnd().is_ok_and(|h| unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() == h.0
        }) {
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
#[derive(Default)]
struct AltPair(Option<(u32,std::time::Instant)>);
impl AltPair {
    fn press(&mut self, key:u32, now:std::time::Instant)->bool {
        if self.0.take().is_some_and(|(first,time)|first==key && now.duration_since(time).as_millis()<=380) {
            return true
        }
        self.0=Some((key,now));
        false
    }
}
#[test]
fn alt_pair_requires_two_distinct_presses_within_the_interval(){
    let mut pair=AltPair::default();
    let start=std::time::Instant::now();
    let offset=|n|start+std::time::Duration::from_millis(n);
    assert!(!pair.press(78,start));
    assert!(!pair.press(78,offset(500)));
    assert!(pair.press(78,offset(560)));
    assert!(!pair.press(78,offset(600)));
    assert!(!pair.press(190,offset(610)));
    pair.0=None;
    assert!(!pair.press(190,offset(620)));
    assert!(pair.press(190,offset(650)));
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
            let settings=controller.CoreWebView2()?.Settings()?;
            settings.SetAreDefaultContextMenusEnabled(false)?;
            let credentials=settings.cast::<ICoreWebView2Settings4>()?;
            credentials.SetIsPasswordAutosaveEnabled(false)?;
            credentials.SetIsGeneralAutofillEnabled(false)?;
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
            let pair=Mutex::new(AltPair::default());
            controller.add_AcceleratorKeyPressed(
                &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                    args.PhysicalKeyStatus(&mut status)?;
                    let mut key = 0;
                    args.VirtualKey(&mut key)?;
                    if matches!(key,18|164|165) {pair.lock().unwrap().0=None;}
                    if status.IsKeyReleased.as_bool() {
                        return Ok(());
                    }
                    let k = chord(key);
                    let action = bindings
                        .lock()
                        .unwrap()
                        .iter()
                        .find(|(b, _)| b == &k)
                        .map(|(_, a)| a.clone());
                    if let Some(cmd) = action {
                        pair.lock().unwrap().0=None;
                        args.SetHandled(true)?;
                        if !status.WasKeyDown.as_bool() {
                            dispatch(&app, &id, &cmd)
                        }
                    } else {
                        // Never register a global hook. Read live ownership after a tab move.
                        let eligible = GetKeyState(18)<0 && [16,17,91,92].iter().all(|&vk|GetKeyState(vk)>=0)
                            && app.try_state::<crate::State>().is_some_and(|state|{
                                let Ok(s)=state.0.try_lock() else{return false};
                                if s.prefs["nnAlt"]!=true || !s.selected[1..].contains(&id){return false}
                                let ch=s.prefs["nnKey"].as_str().and_then(|t|t.chars().next()).unwrap_or('n');
                                let code=windows_sys::Win32::UI::Input::KeyboardAndMouse::VkKeyScanW(ch as u16);
                                code>=0 && code as u32==key
                            });
                        if eligible {
                            args.SetHandled(true)?;
                            if !status.WasKeyDown.as_bool() && pair.lock().unwrap().press(key,std::time::Instant::now()){
                                dispatch(&app,&id,"new")
                            }
                        } else {pair.lock().unwrap().0=None;}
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

const KINDS:[(&str,COREWEBVIEW2_PERMISSION_KIND);6]=[
    ("microphone",COREWEBVIEW2_PERMISSION_KIND_MICROPHONE),
    ("camera",COREWEBVIEW2_PERMISSION_KIND_CAMERA),
    ("notifications",COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS),
    ("location",COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION),
    ("clipboard",COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ),
    ("downloads",COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS),
];
fn permission_change(data:&Value)->Result<Option<(COREWEBVIEW2_PERMISSION_KIND,COREWEBVIEW2_PERMISSION_STATE)>>{
    if data.get("kind").is_none() && data.get("choice").is_none(){return Ok(None)}
    let kind=KINDS.iter().find(|(name,_)|data["kind"]==*name).ok_or("Unknown permission")?.1;
    let choice=match data["choice"].as_str(){
        Some("ask")=>COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
        Some("allow")=>COREWEBVIEW2_PERMISSION_STATE_ALLOW,
        Some("block")=>COREWEBVIEW2_PERMISSION_STATE_DENY,
        _=>return Err("Unknown permission state".into())
    };
    Ok(Some((kind,choice)))
}

fn profile_permissions(v:&Webview,change:Option<(COREWEBVIEW2_PERMISSION_KIND,COREWEBVIEW2_PERMISSION_STATE)>)->Result<Value>{
    let (tx,rx)=mpsc::channel();
    v.with_webview(move |platform|unsafe{
        let done=tx.clone();
        let start=|| -> windows_core::Result<()>{
            let profile=platform.controller().CoreWebView2()?.cast::<ICoreWebView2_13>()?.Profile()?.cast::<ICoreWebView2Profile4>()?;
            if let Some((kind,choice))=change{
                return profile.SetPermissionState(kind,&windows_core::HSTRING::from("https://chatgpt.com"),choice,
                    &webview2_com::SetPermissionStateCompletedHandler::create(Box::new(move|result|{
                        let _=done.send(result.map(|_|Value::Null).map_err(err));
                        Ok(())
                    })))
            }
            profile.GetNonDefaultPermissionSettings(&webview2_com::GetNonDefaultPermissionSettingsCompletedHandler::create(Box::new(move|result,list|{
                let read=||->Result<Value>{
                    result.map_err(err)?;
                    let list=list.ok_or("Missing permission collection")?;
                    let mut count=0;
                    list.Count(&mut count).map_err(err)?;
                    let mut out=json!({});
                    for i in 0..count{
                        let item=list.GetValueAtIndex(i).map_err(err)?;
                        let mut raw=windows_core::PWSTR::null();
                        item.PermissionOrigin(&mut raw).map_err(err)?;
                        if !Url::parse(&webview2_com::take_pwstr(raw)).is_ok_and(|u|chat(&u)){continue}
                        let mut kind=COREWEBVIEW2_PERMISSION_KIND::default();
                        let mut state=COREWEBVIEW2_PERMISSION_STATE::default();
                        item.PermissionKind(&mut kind).map_err(err)?;
                        item.PermissionState(&mut state).map_err(err)?;
                        if let Some((key,_))=KINDS.iter().find(|(_,k)|*k==kind){
                            out[*key]=json!(if state==COREWEBVIEW2_PERMISSION_STATE_ALLOW{"allow"}else{"block"});
                        }
                    }
                    Ok(out)
                };
                let _=done.send(read());
                Ok(())
            })))
        };
        if let Err(e)=start(){let _=tx.send(Err(err(e)));}
    }).map_err(err)?;
    rx.recv_timeout(std::time::Duration::from_secs(10)).map_err(err)?
}
pub(super) fn permissions(v:&Webview,data:&Value)->Result<Value>{
    if let Some(change)=permission_change(data)?{profile_permissions(v,Some(change))?;}
    profile_permissions(v,None)
}
#[test]
fn validate_permission_changes(){
    assert!(permission_change(&json!({})).unwrap().is_none());
    for (name,_) in KINDS{
        for choice in ["allow","block","ask"]{
            assert!(permission_change(&json!({"kind":name,"choice":choice})).unwrap().is_some());
        }
    }
    assert!(permission_change(&json!({"kind":"camera","choice":"yes"})).is_err());
    assert!(permission_change(&json!({"kind":"other","choice":"allow"})).is_err());
}
pub(super) fn hard_reload(v:&Webview)->Result{
    let (tx,rx)=mpsc::channel();
    v.with_webview(move |platform| unsafe {
        let done=tx.clone();
        let op=|| -> windows_core::Result<()> {
            platform.controller().CoreWebView2()?.CallDevToolsProtocolMethod(
                &windows_core::HSTRING::from("Page.reload"),
                &windows_core::HSTRING::from(r#"{"ignoreCache":true}"#),
                &webview2_com::CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result,_| {
                    let _=done.send(result.map_err(err));
                    Ok(())
                })))
        };
        if let Err(e)=op(){let _=tx.send(Err(err(e)));}
    }).map_err(err)?;
    rx.recv_timeout(std::time::Duration::from_secs(10)).map_err(err)?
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
            DataKind::ReferenceSites => COREWEBVIEW2_BROWSING_DATA_KINDS(
                COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE.0 |
                COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY.0 |
                COREWEBVIEW2_BROWSING_DATA_KINDS_DOWNLOAD_HISTORY.0 |
                COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL.0 |
                COREWEBVIEW2_BROWSING_DATA_KINDS_PASSWORD_AUTOSAVE.0 |
                COREWEBVIEW2_BROWSING_DATA_KINDS_SETTINGS.0),
            DataKind::Profile => COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_PROFILE,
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
