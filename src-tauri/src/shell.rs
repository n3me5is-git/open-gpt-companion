//! Window activation, notification area and native Windows shell integration.
#[cfg(windows)]
pub(crate) mod dock;
#[cfg(windows)]
pub(crate) mod appearance;
pub(crate) mod popup;
#[cfg(not(windows))]
pub(crate) mod portable;
#[cfg(not(windows))]
pub(crate) use portable::dock;

fn free_size(p:&serde_json::Value)->(u32,u32){
    let width=p["freeWidth"].as_u64().unwrap_or(420).clamp(360,8192);
    let height=p["freeHeight"].as_u64().unwrap_or(612).clamp(320,8192);
    (width as u32,height as u32)
}

#[test]
fn free_size_is_independent_of_sidebar_width(){
    use serde_json::json;
    assert_eq!(free_size(&json!({"dockWidth":700})),(420,612));
    assert_eq!(free_size(&json!({"freeWidth":405,"freeHeight":580})),(405,580));
    assert_eq!(free_size(&json!({"freeWidth":0,"freeHeight":9000})),(360,8192));
    let config:serde_json::Value=serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    for index in [1,2]{
        let win=&config["app"]["windows"][index];
        assert_eq!(win["width"],420);
        assert_eq!(win["height"],612);
    }
}

pub fn reset_size(w:&tauri::Window)->Result<(),String>{
    reset_with_settings(w,&crate::settings(w.app_handle()))
}

pub fn reset_with_settings(w:&tauri::Window,prefs:&serde_json::Value)->Result<(),String>{
    let (width,height)=free_size(prefs);
    let monitor=w.current_monitor().map_err(err)?.ok_or("Missing display")?;
    let area=monitor.work_area();
    let scale=w.scale_factor().map_err(err)?;
    dock::undock(w);
    if w.is_maximized().map_err(err)? {w.unmaximize().map_err(err)?;}
    let p=w.outer_position().map_err(err)?;
    let frame=w.outer_size().map_err(err)?;
    let client=w.inner_size().map_err(err)?;
    let dw=frame.width.saturating_sub(client.width);
    let dh=frame.height.saturating_sub(client.height);
    let width=((width as f64*scale).round() as u32).saturating_add(dw).min(area.size.width);
    let height=((height as f64*scale).round() as u32).saturating_add(dh).min(area.size.height);
    w.set_size(tauri::PhysicalSize::new(width.saturating_sub(dw),height.saturating_sub(dh))).map_err(err)?;
    let x=area.position.x;
    let y=area.position.y;
    w.set_position(tauri::PhysicalPosition::new(
        p.x.clamp(x,x+(area.size.width-width) as i32),
        p.y.clamp(y,y+(area.size.height-height) as i32)
    )).map_err(err)?;
    geometry::remember_reset(w);
    Ok(())
}
pub(crate) mod geometry;
mod gestures;
#[cfg(windows)]
mod jump;
#[cfg(windows)]
pub fn official(link:&str)->Result<(),()>{
    // Match the Windows AppUriHandler registered by ChatGPT, not Classic.
    let link=crate::private_url(url::Url::parse(link).map_err(|_|())?).ok_or(())?;
    std::thread::spawn(move||unsafe{
        use windows::{core::HSTRING,Win32::{System::Com::*,UI::Shell::{IApplicationActivationManager,ApplicationActivationManager,AO_NONE}}};
        CoInitializeEx(None,COINIT_APARTMENTTHREADED).ok().map_err(|_|())?;
        let result=CoCreateInstance::<_,IApplicationActivationManager>(&ApplicationActivationManager,None,CLSCTX_INPROC_SERVER)
            .and_then(|manager|manager.ActivateApplication(
                &HSTRING::from("OpenAI.Codex_2p2nqsd0c76g0!App"),
                &HSTRING::from(format!("--app-uri-handler --single-argument {link}")),AO_NONE));
        CoUninitialize();
        result.map(|_|()).map_err(|_|())
    }).join().map_err(|_|())?
}

use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt;
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

// One owner for the entire desktop. Geometry callbacks cannot take the session lock.
static SIDE_TWICE: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn is_side(p:&serde_json::Value)->bool {matches!(p["dock"].as_str(),Some("left"|"right"))}

pub fn leaves_side(old:&serde_json::Value,new:&serde_json::Value)->bool {
    is_side(old) && (!is_side(new) || side_label(old)!=side_label(new))
}

#[test]
fn reset_only_the_companion_returning_to_free(){
    use serde_json::json;
    let left=json!({"dock":"left"});
    let right=json!({"dock":"right"});
    let twice=json!({"dock":"right","dockOwner":"second"});
    let free=json!({"dock":"off"});
    assert!(leaves_side(&left,&free) && leaves_side(&twice,&free));
    assert!(leaves_side(&twice,&left) && leaves_side(&right,&twice));
    assert!(!leaves_side(&left,&right) && !leaves_side(&free,&twice));
}

pub fn side_label(p:&serde_json::Value)->&'static str {
    if p["dockOwner"]=="second" && p["secondEnabled"]!=false {"second"} else {"first"}
}
pub fn side_owner()->&'static str {
    if SIDE_TWICE.load(SeqCst) {"second"} else {"first"}
}
pub fn set_owner(p:&serde_json::Value){
    SIDE_TWICE.store(side_label(p)=="second",SeqCst);
}

#[test]
fn one_side_owner_even_for_legacy_preferences(){
    assert_eq!(side_label(&serde_json::json!({"dock":"right"})),"first");
    assert_eq!(side_label(&serde_json::json!({"dockOwner":"second"})),"second");
    assert_eq!(side_label(&serde_json::json!({"dockOwner":"second","secondEnabled":false})),"first");
    assert_eq!(side_label(&serde_json::json!({"dockOwner":"main"})),"first");
}
const LABELS: [&str; 3] = ["main", "first", "second"];
const TASKS: [(&str, &str, &str); 5] = [
    ("main", "Open Main Window", "Apri finestra principale"),
    ("first", "Open Companion Main", "Apri Companion Main"),
    ("second", "Open Companion Twice", "Apri Companion Twice"),
    ("reload", "Reload", "Ricarica"),
    (
        "quit",
        "Quit Open GPT Companion",
        "Esci da Open GPT Companion",
    ),
];
const TRAY: &str = "ogc-shell";
#[derive(Default)]
struct Shell {
    last: AtomicUsize,
    pins: [AtomicBool; 2],
    main_click: AtomicBool,
    keys: gestures::Keys,
    tray_click: AtomicUsize,
    language: AtomicUsize,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn pin(app: &AppHandle, win: &str, on: bool) {
    let idx = match win {
        "first" => 0,
        "second" => 1,
        _ => return,
    };
    app.state::<Shell>().pins[idx].store(on, SeqCst);
    if let Some(w) = app.get_window(win) {
        let _ = w.set_always_on_top(on);
        let _ = w.set_skip_taskbar(
            on || w.is_focused().unwrap_or(false) || !w.is_visible().unwrap_or(false),
        );
    }
}

pub fn toggle(app: &AppHandle, win: &str, force_show: bool) {
    toggle_from(app,win,force_show,false)
}
pub fn toggle_from(app:&AppHandle,win:&str,force_show:bool,_from_main:bool){
    let Some(i) = LABELS.iter().position(|v| *v == win) else {
        return;
    };
    let Some(w) = app.get_window(win) else { return };
    let state = app.state::<Shell>();
    if i==2 && crate::settings(app)["secondEnabled"]==false{return}
    let pinned = i > 0 && state.pins[i - 1].load(SeqCst);
    #[cfg(not(windows))]
    let foreground=w.is_focused().unwrap_or(false);
    #[cfg(windows)]
    let foreground = w
        .hwnd()
        .is_ok_and(|h| unsafe { GetForegroundWindow() == h.0 });
    let visible = w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false);
    crate::diagnostics::record(win, "toggle", true, 0);
    if !force_show && visible && (pinned || foreground) {
        let _ = w.hide();
        crate::visibility_changed(&w);
        dock::undock(&w);
        return;
    }
    #[cfg(not(windows))]
    let candidate=0usize;
    #[cfg(windows)]
    let candidate = if _from_main{
        app.get_window("main").and_then(|main|main.hwnd().ok()).map_or(0,|h|h.0 as usize)
    }else{unsafe { GetForegroundWindow() as usize }};
    if !visible {
        geometry::place(app, &w);
    }
    if i > 0 {
        let _ = w.set_skip_taskbar(true);
    }
    if w.is_minimized().unwrap_or(false){let _=w.unminimize();}
    let prefs=crate::settings(app);
    let side=prefs["dock"].as_str().unwrap_or("off");
    if !visible && win==side_owner() && win==side_label(&prefs) && matches!(side,"left"|"right") && !w.is_maximized().unwrap_or(true){
        let result=dock::show(&w,side,prefs["dockWidth"].as_i64().unwrap_or(420) as i32,candidate);
        let Ok(paired)=result else{return};
        crate::diagnostics::record(win,"dock",paired,0);
        if !paired {
            let _=app.emit_to(win,"shell-error",crate::i18n::tr(crate::i18n::index(prefs["language"].as_str().unwrap_or("en")),"Could not resize the active window. Using free placement.","Affiancamento non disponibile. Finestra libera."));
        }
    }else if geometry::show(&w).is_err(){return}
    let _ = w.set_focus();
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        unsafe {
            SetForegroundWindow(h.0);
        }
    }
    state.last.store(i, SeqCst);
    // Do not re-enter the parent's dispatch lock on a window or plugin callback.
    dispatch(app, LABELS[i], "shown", json!({}));
}

fn dispatch(app: &AppHandle, label: &'static str, action: &'static str, data: Value) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = crate::run(&app, label, action, data) {
            eprintln!("Shell {action}: {e}");
            let _ = app.emit("shell-error", e);
        }
    });
}

fn current(app: &AppHandle) -> &'static str {
    let last = LABELS[app.state::<Shell>().last.load(SeqCst)];
    [last, "main", "first", "second"]
        .into_iter()
        .find(|label| {
            app.get_window(label).is_some_and(|w| {
                w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false)
            })
        })
        .unwrap_or(last)
}

fn command(app: &AppHandle, id: &str) {
    match id {
        "main" | "first" | "second" => toggle(app, id, true),
        "reader" => crate::reader::show(app),
        "info" => {
            if let Ok(mut c) = arboard::Clipboard::new() {
                let _ = c.set_text(format!("Open GPT Companion {}", app.package_info().version));
            }
        }
        "autostart" => {
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                let mut s = crate::settings(&app);
                s["autostart"] = json!(s["autostart"] != true);
                if let Err(e) = crate::run(&app, "main", "save", json!({"settings":s})) {
                    let _ = app.emit("shell-error", e);
                    let _ = configure(&app, &crate::settings(&app));
                }
            });
        }
        "settings" | "accounts" | "logout" => {
            toggle(app, "main", true);
            dispatch(app, "main", "settings", json!({"open":true,"section":id}));
            let _ = app.emit_to("main", "open-settings", id);
        }
        "new" | "temp" => {
            let label = current(app);
            toggle(app, label, true);
            dispatch(
                app,
                label,
                if id == "new" { "new" } else { "temp" },
                json!({}),
            );
        }
        "reload" => dispatch(app, current(app), "reload", json!({"all":true})),
        "quit" => dispatch(app, current(app), "quit", json!({})),
        _ => {}
    }
}

fn menu(app: &AppHandle, lang:usize, auto: bool, browser:bool, second:bool) -> tauri::Result<Menu<tauri::Wry>> {
    let m = Menu::new(app)?;
    let add = |id: &str, en: &str, italian: &str| {
        m.append(&MenuItem::with_id(
            app,
            format!("ogc-{id}"),
            crate::i18n::tr(lang,en,italian),
            true,
            None::<&str>,
        )?)
    };
    let sep = || m.append(&PredefinedMenuItem::separator(app)?);
    let v = &app.package_info().version;
    add(
        "info",
        &format!("{}: Open GPT Companion {v}",crate::i18n::tr(lang,"Copy app info","Copia informazioni")),
        &format!("Copia informazioni: Open GPT Companion {v}"),
    )?;
    add("reload", "Reload", "Ricarica")?;
    sep()?;
    for (id, en, italian) in &TASKS[..3] {
        if *id!="second" || second {add(id, en, italian)?;}
    }
    sep()?;
    if browser {add("reader","Companion Browser","Companion Browser")?;}
    add("new", "New chat", "Nuova chat")?;
    add("temp", "New temporary chat", "Nuova chat temporanea")?;
    sep()?;
    add("accounts", "Accounts", "Account")?;
    add("settings", "Settings", "Impostazioni")?;
    m.append(&CheckMenuItem::with_id(
        app,
        "ogc-autostart",
        if cfg!(windows){crate::i18n::tr(lang,"Start with Windows","Avvia con Windows")}else{crate::i18n::tr(lang,"Start at login","Avvia all’accesso")},
        !*crate::diagnostics::DEMO && crate::storage::portable_dir().is_none(),
        auto,
        None::<&str>,
    )?)?;
    sep()?;
    #[cfg(windows)]
    add("logout", "Log out…", "Disconnetti…")?;
    add("quit", "Quit", "Esci")?;
    Ok(m)
}

pub fn configure(app: &AppHandle, s: &Value) -> Result<(), String> {
    let state = app.state::<Shell>();
    #[cfg(windows)]
    dock::allow_main(app,s["dockMain"]!=false);
    state.main_click.store(s["clickMain"] == true, SeqCst);
    for (i, label) in ["first", "second"].iter().enumerate() {
        pin(app, label, s["pins"][i] != false);
    }
    let lang=crate::i18n::index(s["language"].as_str().unwrap_or("en"));
    #[cfg(windows)]
    let language = 1+lang + if s["secondEnabled"]==false{6}else{0};
    #[cfg(windows)]
    if crate::storage::portable_dir().is_none() && !*crate::diagnostics::DEMO && state.language.swap(language, SeqCst) != language {
        jump::publish(app.config().identifier.clone(), lang,s["secondEnabled"]!=false);
    }
    let auto = app.autolaunch();
    let enabled = s["autostart"] == true;
    let portable=crate::storage::portable_dir().is_some();
    let result = if portable {Ok(())} else {auto.is_enabled().and_then(|v| {
        if v == enabled || *crate::diagnostics::DEMO {
            Ok(())
        } else if enabled {
            auto.enable()
        } else {
            auto.disable()
        }
    })};
    if let Some(tray) = app.tray_by_id(TRAY) {
        tray.set_menu(Some(
            menu(app, lang, !portable && auto.is_enabled().unwrap_or(false),s["references"]==true,s["secondEnabled"]!=false).map_err(err)?,
        ))
        .map_err(err)?;
    }
    if let Err(error) = gestures::register(app, s["hotkey"].as_str().unwrap_or("Alt+Space")) {
        // An unavailable startup binding must not block unrelated preferences.
        // Changes to the binding still fail atomically and retain the working key.
        if registered(app) || crate::settings(app)["hotkey"] != s["hotkey"] {
            return Err(error);
        }
    }
    result.map_err(err)
}

/// Forward argv (including argv[0]) from the single-instance plugin.
pub fn launch(app: &AppHandle, args: Vec<String>) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        for _ in 0..100 {
            if app.try_state::<Shell>().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        if app.try_state::<Shell>().is_none() {
            return;
        }
        match args.get(1).map(String::as_str) {
            Some("--tray") => {}
            Some("--ogc-send"|"--ogc-ask-main"|"--ogc-ask-first"|"--ogc-ask-second")=>crate::files::offer(&app,&args),
            Some(arg) if arg.starts_with("--ogc-") => {
                let id = &arg[6..];
                if TASKS.iter().any(|t| t.0 == id) {
                    command(&app, id);
                }
            }
            _ => toggle(&app, "main", true),
        }
    });
}

pub fn registered(app: &AppHandle) -> bool {
    app.try_state::<Shell>().is_some_and(|s| s.keys.active.lock().unwrap().is_some())
}

pub fn ready(app: &AppHandle) -> bool {
    app.try_state::<Shell>().is_some()
}

#[derive(Debug, PartialEq, Eq)]
enum Startup { Main, TrayOnly, Command }

fn startup(arg: Option<&str>, reload_main: bool) -> Startup {
    if reload_main { return Startup::Main }
    match arg {
        Some("--tray") => Startup::TrayOnly,
        Some(flag) if flag.starts_with("--ogc-") => Startup::Command,
        _ => Startup::Main,
    }
}

#[test]
fn ordinary_starts_open_main_and_login_stays_hidden() {
    assert_eq!(startup(None,false), Startup::Main);
    assert_eq!(startup(Some("--demo"),false), Startup::Main);
    assert_eq!(startup(Some("--tray"),false), Startup::TrayOnly);
    assert_eq!(startup(Some("--tray"),true), Startup::Main);
    assert_eq!(startup(Some("--ogc-ask-first"),true), Startup::Main);
    let config:serde_json::Value=serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let windows=config["app"]["windows"].as_array().unwrap();
    assert_eq!(windows.len(),3);
    assert!(windows.iter().all(|w|w["visible"]==false));
    for flag in ["--ogc-main","--ogc-first","--ogc-second","--ogc-send","--ogc-ask-main"] {
        assert_eq!(startup(Some(flag),false), Startup::Command);
    }
}

pub fn setup(app: &AppHandle,reload_main:bool) -> Result<(), String> {

    if !app.manage(Shell::default()) {
        return Ok(());
    }
    let s = crate::settings(app);
    set_owner(&s);
    for (i, label) in LABELS.into_iter().enumerate() {
        let w = app
            .get_window(label)
            .ok_or_else(|| format!("Missing {label} window"))?;
        #[cfg(windows)]
        if let Some(icon)=app.default_window_icon(){let _=w.set_icon(icon.clone());}
        if i==1 {dock::watch(&w)}
        if !*crate::diagnostics::DEMO { geometry::watch(&w); }
        let a = app.clone();
        let window = w.clone();
        w.on_window_event(move |event| {
            let state = a.state::<Shell>();
            if let WindowEvent::Focused(focus) = event {
                crate::diagnostics::record(label, if *focus {"focus"} else {"blur"}, true, 0);
                if *focus {
                    state.last.store(i, SeqCst);
                }
                if i > 0 {
                    let skip = *focus
                        || state.pins[i - 1].load(SeqCst)
                        || !window.is_visible().unwrap_or(false);
                    let _ = window.set_skip_taskbar(skip);
                }
            }
        });
    }
    let icon = app
        .default_window_icon()
        .ok_or("Missing default application icon")?
        .clone();
    TrayIconBuilder::with_id(TRAY)
        .icon(icon)
        .tooltip("Open GPT Companion")
        .show_menu_on_left_click(cfg!(target_os="linux"))
        .on_menu_event(|app, event| {
            if let Some(id) = event.id().as_ref().strip_prefix("ogc-") {
                command(app, id);
            }
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Down,
                ..
            } => gestures::tray_click(tray.app_handle(), false),
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => gestures::tray_click(tray.app_handle(), true),
            _ => {}
        })
        .build(app)
        .map_err(err)?;
    // A conflicting hotkey should leave the settings UI available.
    #[cfg(windows)]
    appearance::watch(app);
    if let Err(e) = configure(app, &s) {
        eprintln!("Shell configuration: {e}");
        let _ = app.emit("shell-error", e);
    }
    let _ = app.emit("refresh", ());
    let args: Vec<_> = std::env::args_os()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    #[cfg(not(windows))]
    if *crate::diagnostics::DEMO && args.iter().any(|a|a=="--self-test"){
        portable::self_test(app.clone());
        return Ok(());
    }
    // All windows start hidden. Only tray events consult the click preference.
    match startup(args.get(1).map(String::as_str),reload_main) {
        Startup::Main => toggle(app,"main",true),
        Startup::TrayOnly => {},
        Startup::Command => launch(app,args),
    }
    Ok(())
}
