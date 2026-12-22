//! Shared desktop integration for macOS and Linux.
use super::*;
use std::process::Command;

pub fn confirm(text:&str)->Result<bool,String>{
    #[cfg(target_os="macos")]
    let status=Command::new("/usr/bin/osascript").args(["-e","on run argv","-e",
        "display dialog (item 1 of argv) with title \"Open GPT Companion\" buttons {\"Cancel\", \"OK\"} default button 1 cancel button 1",
        "-e","end run",text]).status();
    #[cfg(target_os="linux")]
    let status=Command::new("zenity").args(["--question","--default-cancel","--no-markup",
        "--title=Open GPT Companion","--text",text]).status();
    status.map(|s|s.success()).map_err(err)
}

pub mod dock {
    pub fn active()->bool {crate::platform::active()}
    pub fn stop(){crate::platform::restore()}
    pub fn undock(window:&tauri::Window){if window.label()==crate::shell::side_owner(){stop()}}
    pub fn watch(_:&tauri::Window){}
    pub fn show(w:&tauri::Window,side:&str,width:i32,_:usize)->tauri::Result<bool>{
        let paired=crate::platform::dock(w,side,width);
        if !paired { let _=crate::shell::reset_size(w); }
        if let Err(e)=w.show(){stop();return Err(e)}
        Ok(paired)
    }
}

// Wait for native events on the worker, leaving the UI thread free to process them.
fn expect_visible(window: &tauri::Window, expected: bool) -> Result<(), String> {
    let start = std::time::Instant::now();
    loop {
        if window.is_visible().map_err(err)? == expected {
            return Ok(());
        }
        if start.elapsed() >= std::time::Duration::from_secs(5) {
            return Err(format!("{} did not reach visible={expected}", window.label()));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

fn show_demo(app: &AppHandle, window: &tauri::Window) -> Result<String, String> {
    window.show().map_err(err)?;
    expect_visible(window, true)?;
    let state = crate::run(app, window.label(), "shown", json!({}))?;
    state["active"].as_str().map(str::to_owned)
        .ok_or_else(|| format!("Missing active tab in {}", window.label()))
}

// Probe the live demo page. Only the initial probe writes the draft.
fn check_editor(app: &AppHandle, host: &str, id: &str, predicate: &str) -> Result<(), String> {
    use std::time::{Duration, Instant};
    let state = crate::run(app, host, "state", json!({}))?;
    if state["active"] != id {
        return Err(format!("Wrong active tab in {host}, expected {id}"));
    }
    let view = app.get_webview(id).ok_or("Missing WebKit view")?;
    if view.window().label() != host {
        return Err(format!("Tab {id} did not attach to {host}"));
    }
    let script = format!("(() => {{
        const editor = document.getElementById('prompt-textarea');
        return document.readyState === 'complete' && !!editor &&
            editor.clientWidth > 0 && Boolean({predicate});
    }})()");
    let start = Instant::now();
    loop {
        let (tx, rx) = std::sync::mpsc::channel();
        view.eval_with_callback(script.clone(), move |s| { let _ = tx.send(s); }).map_err(err)?;
        if rx.recv_timeout(Duration::from_secs(1)).is_ok_and(|s| s == "true") {
            return Ok(());
        }
        if start.elapsed() >= Duration::from_secs(15) {
            return Err(format!("Editor check timed out in {host}/{id}: {predicate}"));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

// CI exercises actual child webviews on synthetic offline pages only.
pub fn self_test(app:AppHandle){
    tauri::async_runtime::spawn_blocking(move ||{
        let check=||->Result<(),String>{
            let main=app.get_window("main").ok_or("Missing main window")?;
            let first = show_demo(&app, &main)?;
            check_editor(&app, "main", &first, "editor.value = 'original'")?;
            crate::run(&app, "main", "hide", json!({}))?;
            expect_visible(&main, false)?;
            show_demo(&app, &main)?;
            check_editor(&app, "main", &first, "editor.value === 'original'")?;
            println!("OGC smoke: native visibility");

            let second=crate::run(&app,"main","temp",json!({}))?;
            if second["tabs"].as_array().map(Vec::len)!=Some(2){return Err("Expected two tabs".into())}
            let temp = second["active"].as_str().ok_or("Missing temporary tab")?;
            check_editor(&app, "main", temp, "editor.value = 'temporary'")?;
            crate::run(&app, "main", "select", json!({"id": first}))?;
            check_editor(&app, "main", &first, "editor.value === 'original'")?;
            crate::run(&app, "main", "next", json!({}))?;
            check_editor(&app, "main", temp, "editor.value === 'temporary'")?;
            crate::run(&app, "main", "close", json!({"id": temp}))?;
            check_editor(&app, "main", &first, "editor.value === 'original'")?;
            println!("OGC smoke: tab switching");

            let one = app.get_window("first").ok_or("Missing first companion")?;
            let two = app.get_window("second").ok_or("Missing second companion")?;
            let a = show_demo(&app, &one)?;
            check_editor(&app, "first", &a, "editor.value = 'alpha'")?;
            let b = show_demo(&app, &two)?;
            check_editor(&app, "second", &b, "editor.value = 'beta'")?;
            let pair=crate::run(&app,"second","state",json!({}))?;
            if pair["tabs"].as_array().map(Vec::len)!=Some(2){return Err("Missing shared strip".into())}
            crate::run(&app, "second", "select", json!({"id": a}))?;
            check_editor(&app, "second", &a, "editor.value === 'alpha'")?;
            check_editor(&app, "first", &b, "editor.value === 'beta'")?;
            crate::run(&app,"second","close",json!({}))?;
            expect_visible(&two, false)?;
            expect_visible(&one, true)?;
            check_editor(&app, "first", &b, "editor.value === 'beta'")?;
            println!("OGC smoke: companion reparenting");

            // Exercise the composer without persisting settings or moving other apps.
            check_editor(&app, "first", &b,
                "editor.dataset.baseShadow = getComputedStyle(editor).boxShadow")?;
            crate::browser::layout(&app, &b, &json!({"floating": true}));
            check_editor(&app, "first", &b,
                "document.getElementById('ogc-composer-card') &&
                 getComputedStyle(editor).boxShadow !== editor.dataset.baseShadow")?;
            crate::browser::layout(&app, &b, &json!({"floating": false}));
            check_editor(&app, "first", &b,
                "!document.getElementById('ogc-composer-card') &&
                 getComputedStyle(editor).boxShadow === editor.dataset.baseShadow &&
                 editor.value === 'beta'")?;
            println!("OGC smoke: floating composer");
            Ok(())
        };
        match check(){
            Ok(())=>{println!("OGC desktop smoke passed");app.exit(0)}
            Err(e)=>{eprintln!("Desktop smoke failed: {e}");app.exit(1)}
        }
    });
}
