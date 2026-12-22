//! Windows browser host. All parent commands are deferred off WebView2 callbacks.
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{LazyLock, Mutex},
};
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Webview, WebviewUrl, Window,
};
use url::Url;
#[cfg(windows)]
mod native;
#[cfg(not(windows))]
#[path="browser/webkit.rs"]
mod native;

type Result<T = ()> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
static PROFILES: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
static TITLES: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);

pub fn title(id: &str) -> Option<String> {
    TITLES.lock().unwrap().get(id).cloned()
}

pub fn forget(id: &str) {
    crate::zoom::forget(id);
    TITLES.lock().unwrap().remove(id);
    PROFILES.lock().unwrap().remove(id);
}
fn directory(app: &AppHandle, account: &str) -> Result<PathBuf> {
    // Hex is injective even on case-insensitive file systems.
    let key = account
        .bytes()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    if key.len() > 240 || key.is_empty() {
        return Err("Invalid account name length".into());
    }
    Ok(app
        .path()
        .app_local_data_dir()
        .map_err(err)?
        .join("profiles")
        .join(key))
}
fn chat(u: &Url) -> bool {
    u.scheme() == "https"
        && u.host_str() == Some("chatgpt.com")
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
}
pub fn saved(u: &Url) -> bool {
    if !chat(u) {
        return false;
    }
    let path = u
        .path()
        .trim_end_matches('/')
        .split('/')
        .skip(1)
        .collect::<Vec<_>>();
    matches!(path.as_slice(),["c",id]|["g",_,"c",id] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b==b'-' || b==b'_'))
        && !u
            .query_pairs()
            .any(|(k, v)| k == "temporary-chat" && v == "true")
}
pub fn custom_url(u:&Url)->bool{
    u.scheme()=="https" && u.username().is_empty() && u.password().is_none()
        && u.port().is_none() && u.domain().is_some_and(|host|{
            let h=host.trim_end_matches('.');
            h.contains('.') && !h.ends_with(".localhost") && !h.ends_with(".local")
        })
}

fn auth_popup(u:&Url)->bool{
    allowed(u) && (matches!(u.host_str(),Some(
        "auth.openai.com"|"auth0.openai.com"|"accounts.google.com"|
        "login.live.com"|"login.microsoftonline.com"|"appleid.apple.com"|"account.apple.com"
    )) || (chat(u) && ["/auth/","/api/auth/","/oauth/"].iter().any(|prefix|u.path().starts_with(prefix))))
}

// Diagnostics use a closed vocabulary. Authentication URLs can contain secrets.
fn route_event(u:&Url)->&'static str{
    match u.host_str(){
        Some("accounts.google.com")=>"nav-google",
        Some("auth.openai.com"|"auth0.openai.com")=>"nav-auth",
        Some("chatgpt.com") if auth_popup(u)=>"nav-return",
        Some("chatgpt.com")=>"nav-chat",
        Some("challenges.cloudflare.com")=>"nav-challenge",
        Some(h) if h.starts_with("accounts.google.") || h.ends_with(".google.com")=>"nav-provider",
        _=>"nav-other",
    }
}
fn allowed(u: &Url) -> bool {
    u.username().is_empty() && u.password().is_none() && u.scheme() == "https"
        && u.port().is_none()
        && u.host_str().is_some_and(|h| {
            [
                "chatgpt.com",
                "openai.com",
                "oaiusercontent.com",
                "oaistatic.com",
            ]
            .iter()
            .any(|d| h == *d || h.ends_with(&format!(".{d}")))
                || matches!(
                    h,
                    "accounts.google.com"
                        | "login.live.com"
                        | "login.microsoftonline.com"
                        | "appleid.apple.com"
                        | "account.apple.com"
                        | "auth0.openai.com"
                )
        })
}
fn bounds(w: &Window) -> Result<(PhysicalPosition<i32>, PhysicalSize<u32>)> {
    let sz = w.inner_size().map_err(err)?;
    let scale=w.scale_factor().map_err(err)?;
    let width=sz.width.saturating_sub(crate::reader::reserved(w,sz.width,scale));
    let y = (44.0 * scale).round() as u32;
    Ok((
        PhysicalPosition::new(0, y as i32),
        PhysicalSize::new(width.max(1), sz.height.saturating_sub(y).max(1)),
    ))
}
pub fn resize_chat(window:&Window){
    if window.is_minimized().unwrap_or(false) || window.inner_size().is_ok_and(|s|s.width==0||s.height==0){return}
    if let Ok((pos,size))=bounds(window){
        for v in window.webviews(){
            if PROFILES.lock().unwrap().contains_key(v.label()){
                let _=v.set_bounds(tauri::Rect{position:pos.into(),size:size.into()});
            }
        }
    }
}
fn watch(w: &Window) {
    static WATCH: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut list = WATCH.lock().unwrap();
    if list.iter().any(|s| s == w.label()) {
        return;
    }
    list.push(w.label().into());
    drop(list);
    let window = w.clone();
    w.on_window_event(move |e| {
        if matches!(e, tauri::WindowEvent::Destroyed) {
            WATCH.lock().unwrap().retain(|s| s != window.label());
        }
        if matches!(
            e,
            tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }
        ) {
            resize_chat(&window);
        }
    });
}
fn host(app: &AppHandle, win: &str) -> Result<Window> {
    let w = app.get_window(win).ok_or("Unknown window")?;
    watch(&w);
    Ok(w)
}
fn refresh(app: &AppHandle) {
    let _ = app.emit("refresh", ());
}
fn ready(v: Webview) {
    tauri::async_runtime::spawn_blocking(move || {
        let app = v.app_handle();
        apply(app, v.label(), &crate::settings(app));
        crate::session::changed(app);
        refresh(app);
    });
}
pub fn create(
    app: &AppHandle,
    win: &str,
    id: &str,
    account: &str,
    temporary: bool,
    url: Option<String>,
    s: &Value,
) -> Result {
    let w = host(app, win)?;
    let start = if temporary {
        "https://chatgpt.com/?temporary-chat=true"
    } else {
        url.as_deref().unwrap_or("https://chatgpt.com/")
    };
    let u = Url::parse(start).map_err(err)?;
    if !custom_url(&u){return Err("Expected an HTTPS URL".into())}
    let custom_origin=(!chat(&u)).then(||u.origin());
    #[cfg(windows)]
    let language = s["webLanguage"].as_str().unwrap_or("en-US");
    #[cfg(windows)]
    let language = if language.len() <= 35
        && language
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        language
    } else {
        "en-US"
    };
    let handle = app.clone();
    let label = id.to_owned();
    let demo = *crate::diagnostics::DEMO;
    let page = if demo { WebviewUrl::App("demo.html".into()) } else { WebviewUrl::External(u) };
    let folder = if demo { app.path().app_local_data_dir().map_err(err)?.join("demo") } else {directory(app, account)?};
    let nav_window=win.to_owned();
    let popup_window=nav_window.clone();
    let builder = WebviewBuilder::new(id, page).zoom_hotkeys_enabled(cfg!(windows));
    #[cfg(not(windows))]
    let builder = crate::platform::profile(builder,folder,account,demo);
    #[cfg(windows)]
    let builder = builder.data_directory(folder)
        .additional_browser_args(&format!(
            "--disable-features=msWebOOUI,msPdfOOUI --lang={language}"
        ))
        ;
    let builder=builder.disable_drag_drop_handler()
        .on_navigation(move |u| if demo {
            (u.host_str() == Some("tauri.localhost") || ((cfg!(debug_assertions)||u.scheme()=="tauri") && u.host_str()==Some("localhost"))) && u.path() == "/demo.html"
        } else {
            let ok=allowed(u) || (custom_url(u) && custom_origin.as_ref()==Some(&u.origin())) || u.as_str().starts_with("blob:https://chatgpt.com/");
            crate::diagnostics::record(&nav_window,route_event(u),ok,0);
            ok
        })
        .on_new_window(move |u, _| {
            if demo {
                if u.as_str()=="https://example.org/" && crate::settings(&handle)["references"]==true{
                    crate::reader::open(&handle,u);
                }
                return NewWindowResponse::Deny;
            }
            if crate::reader::emergency(&u) && crate::settings(&handle)["allowPopups"]==true {
                return NewWindowResponse::Allow;
            }
            // Keep window.opener and the WebView2 session for provider callbacks.
            if auth_popup(&u) {
                crate::diagnostics::record(&popup_window,"auth-popup",true,0);
                return NewWindowResponse::Allow;
            }
            crate::diagnostics::record(&popup_window,"other-popup",chat(&u),0);
            if chat(&u) {
                let a = handle.clone();
                let key = label.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    if let Some(v) = a.get_webview(&key) {
                        let _ = v.navigate(u);
                    }
                });
            } else if crate::reader::external(&u) {
                crate::reader::open(&handle,u);
            }
            NewWindowResponse::Deny
        })
        .on_document_title_changed(|v, text| {
            // Session persistence filters private chat routes. Keep titles out of diagnostics.
            let caption = text.trim().trim_end_matches(" - ChatGPT").trim_start_matches("ChatGPT - ");
            let mut labels = TITLES.lock().unwrap();
            if caption.is_empty() || caption == "ChatGPT" {
                labels.remove(v.label());
            } else {
                labels.insert(v.label().into(), caption.chars().take(100).collect());
            }
            drop(labels);
            crate::session::changed(v.app_handle());
            refresh(v.app_handle());
        })
        .on_page_load(|v, p| {
            if p.event() == PageLoadEvent::Finished {
                crate::diagnostics::record(v.window().label(), "ready", true, 0);
                ready(v)
            }
        });
    let (pos, size) = bounds(&w)?;
    let v = w.add_child(builder, pos, size).map_err(err)?;
    let _=crate::zoom::init(&v,s);
    let live = app.webviews();
    {
        let mut profiles = PROFILES.lock().unwrap();
        profiles.retain(|key, _| live.contains_key(key));
        profiles.insert(id.into(), account.into());
    }
    if let Err(e) = native::attach(&v) {
        let _ = v.close();
        return Err(e);
    }
    apply(app, id, s);
    Ok(())
}
pub fn display(app: &AppHandle, win: &str, id: &str) -> Result {
    let w = host(app, win)?;
    let v = app.get_webview(id).ok_or("Missing tab")?;
    let (pos, size) = bounds(&w)?;
    let old = v.window();
    let transfer = old.label() != win;
    if transfer {
        v.hide().map_err(err)?;
        let start = std::time::Instant::now();
        let moved = v.reparent(&w);
        crate::diagnostics::record(win,"transfer", moved.is_ok(),start.elapsed().as_millis());
        if let Err(e) = moved {
            let _ = v.reparent(&old);
            let _ = v.show();
            return Err(err(e));
        }
    }
    let result = v
        .set_bounds(tauri::Rect {
            position: pos.into(),
            size: size.into(),
        })
        .and_then(|_| v.show())
        .and_then(|_| v.set_focus());
    if transfer && result.is_err() {
        let _ = v.reparent(&old);
        let _ = v.show();
    }
    result.map_err(err)
}
#[derive(Clone,Copy)]
pub enum DataKind { Profile, Cache, Cookies, LocalStorage, Google, ReferenceSites }
#[cfg(windows)]
pub fn hard_reload_reference(v:&Webview,clear:bool)->Result{
    if !v.label().starts_with("ref-"){return Err("Expected private browser tab".into())}
    if clear{native::clear(v,DataKind::Cache)?;}
    native::hard_reload(v)
}
pub fn clear_reference(v:&Webview)->Result{native::clear(v,DataKind::ReferenceSites)}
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



pub fn clear(app:&AppHandle, account:&str, kind:DataKind)->Result{
    profile_operation(app,account,true,|v|native::clear(v,kind))
}
#[cfg(windows)]
pub fn permissions(app:&AppHandle,account:&str,data:&Value)->Result<Value>{
    profile_operation(app,account,false,|v|native::permissions(v,data))
}
fn profile_operation<T:Default>(app:&AppHandle,account:&str,skip_missing:bool,op:impl FnOnce(&Webview)->Result<T>)->Result<T>{
    let views = app.webviews();
    let id = PROFILES
        .lock()
        .unwrap()
        .iter()
        .find(|(k, a)| a.as_str() == account && views.contains_key(*k))
        .map(|(k, _)| k.clone());
    if let Some(v) = id.and_then(|k| views.get(&k)) {
        return op(v);
    }
    let dir = directory(app, account)?;
    if !cfg!(target_os="macos") && !dir.exists() {
        if skip_missing{return Ok(T::default())}
        std::fs::create_dir_all(&dir).map_err(err)?;
    }
    let w = app.get_window("main").ok_or("Missing main window")?;
    let builder = WebviewBuilder::new(
        uuid::Uuid::new_v4().to_string(),
        WebviewUrl::External(Url::parse("about:blank").unwrap()),
    );
    #[cfg(windows)]
    let builder=builder.data_directory(dir);
    #[cfg(not(windows))]
    let builder=crate::platform::profile(builder,dir,account,false);
    let v = w
        .add_child(
            builder,
            PhysicalPosition::new(-10, -10),
            PhysicalSize::new(1u32, 1u32),
        )
        .map_err(err)?;
    let result = op(&v);
    let _ = v.close();
    result
}
fn scoped(v: &Webview, body: &str) {
    let _ = v.eval(format!(
        "(()=>{{if(self!==top||location.origin!=='https://chatgpt.com'||/^\\/(auth|login|signup|oauth|api)(\\/|$)/i.test(location.pathname))return;{body}\n}})()"
    ));
}
fn custom_allowed(settings: &Value, safe: bool) -> bool {
    !safe && settings["customEnabled"] != false
}

#[test]
fn custom_code_policy_preserves_legacy_preferences() {
    let mut prefs = json!({"css":"sample", "js":"example"});
    assert!(custom_allowed(&prefs, false));
    assert!(!custom_allowed(&prefs, true));
    prefs["customEnabled"] = json!(false);
    assert!(!custom_allowed(&prefs, false));
    assert_eq!(prefs["js"], "example");
}

pub fn layout(app:&AppHandle,id:&str,s:&Value){
    let Some(v)=app.get_webview(id) else{return};
    let on=s["floating"]==true && v.window().label()!="main";
    let script=format!("const floating={on};{}",include_str!("browser/floating.js"));
    if *crate::diagnostics::DEMO {
        let _=v.eval(format!("(()=>{{{script}\n}})()"));
    } else {scoped(&v,&script)}
}

pub fn memory(app:&AppHandle,id:&str,low:bool) {
    if let Some(v)=app.get_webview(id){native::memory(&v,low)}
}

pub fn navigate(app:&AppHandle,id:&str,back:bool,it:bool)->Result{
    let v=app.get_webview(id).ok_or("Missing tab")?;
    if native::navigate(&v,back)? {Ok(())}
    else {Err(if it {"Nessuna pagina disponibile in questa direzione"} else {"No page in this direction"}.into())}
}

#[cfg(windows)]
pub fn media_inputs(app:&AppHandle,account:&str)->Result<Value>{
    let ids:Vec<_>=PROFILES.lock().unwrap().iter().filter(|(_,name)|name.as_str()==account)
        .map(|(id,_)|id.clone()).collect();
    let (tx,rx)=std::sync::mpsc::channel();
    for id in ids {
        let Some(v)=app.get_webview(&id) else {continue};
        let sender=tx.clone();
        scoped(&v,"void window.__ogcInputs?.refresh()");
        tauri::async_runtime::spawn_blocking(move||{
            for attempt in 0..10 {
                let (reply,rx)=std::sync::mpsc::channel();
                let query=if attempt<9 {
                    "location.origin!=='https://chatgpt.com'?null:window.__ogcInputs?.pending()?false:window.__ogcInputs?.list()"
                } else {
                    "location.origin==='https://chatgpt.com'?window.__ogcInputs?.list():null"
                };
                if v.eval_with_callback(query,move|r|{let _=reply.send(r);}).is_err(){break}
                let Ok(raw)=rx.recv_timeout(std::time::Duration::from_millis(300)) else{break};
                if raw=="false"{std::thread::sleep(std::time::Duration::from_millis(40));continue}
            if raw.len()<=65536 {
                if let Ok(rows)=serde_json::from_str::<Vec<Value>>(&raw){
                    let _=sender.send(rows);
                }
            }
            break;
            }
        });
    }
    drop(tx);
    let end=std::time::Instant::now()+std::time::Duration::from_millis(800);
    let mut devices=Vec::new();
    while let Ok(rows)=rx.recv_timeout(end.saturating_duration_since(std::time::Instant::now())){
        for row in rows.into_iter().take(64) {
            if matches!(row["kind"].as_str(),Some("audioinput"|"videoinput"))
                && row["id"].as_str().is_some_and(|s|!s.is_empty() && s.len()<=512)
                && row["label"].as_str().is_some_and(|s|!s.is_empty() && s.len()<=512)
                && !devices.iter().any(|d:&Value| d["kind"]==row["kind"] && d["id"]==row["id"]) {
                devices.push(json!({"id":row["id"],"kind":row["kind"],"label":row["label"]}));
            }
        }
    }
    Ok(Value::Array(devices))
}
pub fn apply(app: &AppHandle, id: &str, s: &Value) {
    let Some(v) = app.get_webview(id) else { return };
    native::configure(&v, s);
    layout(app,id,s);
    #[cfg(not(windows))]
    if !*crate::diagnostics::DEMO {
        scoped(&v,"if(!window.__ogcMenu){window.__ogcMenu=true;window.addEventListener('contextmenu',e=>e.preventDefault(),true)}");
    }
    if *crate::diagnostics::DEMO {return}
    scoped(&v,include_str!("browser/links.js"));
    #[cfg(windows)]
    let media_account=PROFILES.lock().unwrap().get(id).cloned();
    #[cfg(windows)]
    if let Some(account)=media_account{
        let selected=s["mediaInputs"].as_array().and_then(|list|list.iter().find(|r|r["account"]==account));
        let prefs=selected.map(|r|json!({"audio":r["audio"],"video":r["video"]})).unwrap_or(json!({}));
        scoped(&v,&format!("{}\nconfigureInputs({prefs});",include_str!("browser/media.js")));
    }
    let custom = custom_allowed(s, *crate::diagnostics::SAFE);
    let css=if custom{s["css"].as_str().unwrap_or("")}else{""};
    let options =
        json!({"css":css,"lang":s["webLanguage"],"shortcuts":s["shortcuts"]});
    scoped(
        &v,
        &format!("const prefs={options};{}", include_str!("browser/theme.js")),
    );
    if let Some(js) = s["js"].as_str().filter(|j| custom && !j.trim().is_empty()) {
        scoped(
            &v,
            &format!(
                "if(window.__ogcCustom!=={}){{window.__ogcCustom={};(()=>{{\n{js}\n}})()}}",
                json!(js),
                json!(js)
            ),
        );
    } else {
        scoped(&v, "delete window.__ogcCustom")
    }
}
pub fn delete(app: &AppHandle, id: &str) {
    if let Some(v) = app.get_webview(id) {
        if v.url().is_ok_and(|u| saved(&u)) {
            scoped(&v, include_str!("browser/delete.js"))
        }
    }
}
// Serialize the character as a JS string literal, including quotes and backslashes.
fn gesture_literal(value:Option<&str>)->String{
    let key=value.and_then(|s|{
        let mut chars=s.chars();
        let c=chars.next()?;
        (chars.next().is_none() && c.len_utf16()==1 && !c.is_control() && !c.is_whitespace()).then_some(c.to_ascii_lowercase())
    }).unwrap_or('n');
    serde_json::json!(key).to_string()
}
// A document can move between windows. Its last installed generation must
// be comparable across both windows, while cancellation stays per window.
fn next_show(counter: &std::sync::atomic::AtomicU64) -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let generation = NEXT.fetch_add(1, SeqCst) + 1;
    counter.fetch_max(generation, SeqCst);
    generation
}
pub fn shown(app: &AppHandle, id: &str) {
    let Some(v) = app.get_webview(id) else { return };
    let win = v.window().label().to_string();
    let prefs=crate::settings(app);
    let gesture=gesture_literal(prefs["nnKey"].as_str());
    if prefs["nn"] != true {
        return;
    }
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
    static SHOW:[AtomicU64;3]=[AtomicU64::new(0),AtomicU64::new(0),AtomicU64::new(0)];
    let Some(index)=crate::NAMES.iter().position(|name|*name==win) else{return};
    let counter=&SHOW[index];
    let generation=next_show(counter);
    let duration=crate::settings(app)["nnSeconds"].as_u64().unwrap_or(3).clamp(1,8)*1000;
    let nonce = uuid::Uuid::new_v4().simple().to_string();
    let key = id.to_owned();
    let start=std::time::Instant::now();
    tauri::async_runtime::spawn_blocking(move || {
        let mut arm=true;
        while counter.load(SeqCst)==generation && v.window().label()==win {
            let elapsed=start.elapsed().as_millis() as u64;
            if elapsed>duration+250 {break}
            // A navigation can replace the document before the editor mounts.
            // Reinstall only in a fresh document, within the original time budget.
            let install=if arm && elapsed<duration {
                format!("if(!window.__ogcShow||window.__ogcShow<{generation}){{window.__ogcShow={generation};const duration={};const gestureKey={gesture};(()=>{{{}\n}})()}}",duration-elapsed,include_str!("browser/gesture.js"))
            }else{String::new()};
            let script=format!(r#"(()=>{{
                if(location.href==='about:blank')return 'loading';
                if(self!==top||(!{}&&(location.origin!=='https://chatgpt.com'||/^\/(auth|login|signup|oauth|api)(\/|$)/i.test(location.pathname))))return null;
                const nonce='{nonce}';
                {install}
                return window.__ogcGesture ? window.__ogcGesture(nonce) : 'loading'
            }})()"#,*crate::diagnostics::DEMO);
            let (tx,rx)=std::sync::mpsc::channel();
            if v.eval_with_callback(script,move |r|{let _=tx.send(r);}).is_err(){break}
            match rx.recv_timeout(std::time::Duration::from_millis(300)).as_deref(){
                Ok("true") if counter.load(SeqCst)==generation && v.window().label()==win=>{
                    native::dispatch(v.app_handle(),&key,"new");
                    break
                }
                Ok("false")=>arm=false,
                Ok("null")=>break,
                Ok(_)=>arm=true,
                Err(_)=>arm=true,
            }
            std::thread::sleep(std::time::Duration::from_millis(65));
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_moved_document_can_rearm_in_either_companion() {
        use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
        let first = AtomicU64::new(0);
        let second = AtomicU64::new(0);
        next_show(&first);
        let a = next_show(&first);
        let b = next_show(&second);
        assert!(b > a);
        assert_eq!(first.load(SeqCst), a);
        assert!(next_show(&first) > b);
        assert_eq!(second.load(SeqCst), b);
    }
    #[test]
    fn gesture_accepts_single_characters_and_quotes_them(){
        for c in [".",",",";","'","\"","\\","è","1"]{
            assert_eq!(gesture_literal(Some(c)),serde_json::json!(c).to_string());
        }
        assert_eq!(gesture_literal(Some("Q")),r#""q""#);
        for bad in [None,Some(""),Some(".."),Some(" "),Some("\n"),Some("Enter"),Some("';alert(1)")]{assert_eq!(gesture_literal(bad),r#""n""#)}
    }
    #[test]
    fn provider_windows_are_strictly_scoped(){
        for (url,expected) in [
            ("https://accounts.google.com/signin",true),
            ("https://auth.openai.com/authorize",true),
            ("https://chatgpt.com/api/auth/callback/example",true),
            ("https://chatgpt.com/c/abc",false),
            ("https://accounts.google.com.example.org",false),
            ("https://accounts.google.com:444",false),
            ("http://auth.openai.com",false),
            ("https://user@auth.openai.com",false),
        ]{assert_eq!(auth_popup(&Url::parse(url).unwrap()),expected)}
    }
    #[test]
    fn custom_tabs_restrict_schemes_and_shell_origins(){
        for value in ["http://example.org","https://tauri.localhost/","https://tauri.localhost./","https://127.0.0.1","https://user@example.com","javascript:void(0)","file:///tmp/test"]{
            assert!(!custom_url(&Url::parse(value).unwrap()));
        }
        assert!(custom_url(&Url::parse("https://example.org/path").unwrap()));
    }
    #[test]
    fn routes() {
        for (u, expected) in [
            ("https://chatgpt.com/c/abc-123", true),
            ("https://chatgpt.com/g/g-a/c/abc", true),
            ("https://chatgpt.com/?temporary-chat=true", false),
            ("https://chatgpt.com/c/a?temporary-chat=true", false),
            ("https://chatgpt.com/share/a", false),
            ("https://chatgpt.com.example.org/c/a", false),
            ("https://chatgpt.com/c/a%2Fb", false),
        ] {
            assert_eq!(saved(&Url::parse(u).unwrap()), expected);
        }
    }
}
