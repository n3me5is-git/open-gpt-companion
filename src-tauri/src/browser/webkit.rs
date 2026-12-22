//! WebKit adapter for macOS and Linux. Remote pages get no native IPC grants.
use super::*;

pub(super) fn attach(_:&Webview)->Result {Ok(())}
pub(super) fn configure(v:&Webview,s:&Value){
    let config=json!({"enabled":s["nnAlt"],"key":s["nnKey"],"code":s["nnCode"]});
    let _=v.eval(format!("window.__ogcAltPair?.({config})"));
}
pub(super) fn memory(_:&Webview,_:bool){}
pub(super) fn navigate(v:&Webview,back:bool)->Result<bool>{
    v.eval(if back{"history.back()"}else{"history.forward()"}).map_err(err)?;
    Ok(true)
}
pub(super) fn clear(v:&Webview,kind:DataKind)->Result{
    if matches!(kind,DataKind::Profile){return v.clear_all_browsing_data().map_err(err)}
    if !matches!(kind,DataKind::Cookies|DataKind::Google){
        return Err("Selective WebKit storage clearing is unavailable".into())
    }
    for cookie in v.cookies().map_err(err)? {
        if matches!(kind,DataKind::Cookies) || cookie.domain().is_some_and(google_domain){
            v.delete_cookie(cookie).map_err(err)?;
        }
    }
    Ok(())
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
        if state["active"].as_str() != Some(key.as_str()) || state["settings"]["nnAlt"]!=true
            || (!*crate::diagnostics::DEMO && !v.url().is_ok_and(|url|chat(&url))) {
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
