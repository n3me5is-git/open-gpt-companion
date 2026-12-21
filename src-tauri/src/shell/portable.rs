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
    pub fn undock(window:&tauri::Window){if window.label()=="first"{stop()}}
    pub fn watch(_:&tauri::Window){}
    pub fn show(w:&tauri::Window,side:&str,width:i32,_:usize)->tauri::Result<bool>{
        let paired=crate::platform::dock(w,side,width);
        if let Err(e)=w.show(){stop();return Err(e)}
        Ok(paired)
    }
}

pub mod popup {
    use super::*;
    use std::sync::{Mutex,mpsc};
    type Pending=(String,mpsc::Sender<usize>);
    static SLOT:Mutex<Option<Pending>>=Mutex::new(None);
    pub fn install(app:&AppHandle){
        app.on_menu_event(|_,event|{
            let mut slot=SLOT.lock().unwrap();
            let Some((prefix,tx))=slot.as_ref() else{return};
            let id:&str=event.id().as_ref();
            if let Some(i)=id.strip_prefix(prefix.as_str()).and_then(|v|v.parse().ok()){
                let _=tx.send(i);
                slot.take();
            }
        });
    }
    pub fn open(app:&AppHandle,win:&str,data:Value)->Result<Value,String>{
        let w=app.get_window(win).ok_or("Missing window")?;
        let menu=Menu::new(app).map_err(err)?;
        let prefix=format!("popup-{}-",uuid::Uuid::new_v4());
        for (i,item) in data["items"].as_array().ok_or("Missing menu")?.iter().take(32).enumerate(){
            let label=item["text"].as_str().unwrap_or("");
            if label.is_empty(){
                menu.append(&PredefinedMenuItem::separator(app).map_err(err)?).map_err(err)?;
            }else{
                menu.append(&MenuItem::with_id(app,format!("{prefix}{i}"),label,true,None::<&str>).map_err(err)?).map_err(err)?;
            }
        }
        let (tx,rx)=mpsc::channel();
        *SLOT.lock().unwrap()=Some((prefix.clone(),tx));
        let x=data["x"].as_f64().unwrap_or_default();
        let y=data["y"].as_f64().unwrap_or_default();
        let opened=w.popup_menu_at(&menu,tauri::LogicalPosition::new(x,y));
        let choice=opened.as_ref().ok().and_then(|_|rx.recv_timeout(std::time::Duration::from_secs(60)).ok());
        let mut slot=SLOT.lock().unwrap();
        if slot.as_ref().is_some_and(|(key,_)|key==&prefix){slot.take();}
        opened.map_err(err)?;
        Ok(json!(choice))
    }
}

// CI exercises actual child webviews on synthetic offline pages only.
pub fn self_test(app:AppHandle){
    tauri::async_runtime::spawn_blocking(move ||{
        let check=||->Result<(),String>{
            let main=app.get_window("main").ok_or("Missing main window")?;
            main.show().map_err(err)?;
            let initial=crate::run(&app,"main","shown",json!({}))?;
            let first=initial["active"].as_str().ok_or("Missing tab")?;
            let v=app.get_webview(first).ok_or("Missing WebKit view")?;
            let mut ready=false;
            for _ in 0..60{
                let (tx,rx)=std::sync::mpsc::channel();
                v.eval_with_callback("!!document.getElementById('prompt-textarea')",move|s|{let _=tx.send(s);}).map_err(err)?;
                if rx.recv_timeout(std::time::Duration::from_secs(1)).is_ok_and(|s|s=="true"){ready=true;break}
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            if !ready{return Err("Offline editor failed to load".into())}
            let second=crate::run(&app,"main","temp",json!({}))?;
            if second["tabs"].as_array().map(Vec::len)!=Some(2){return Err("Expected two tabs".into())}
            let after=crate::run(&app,"main","close",json!({"id":second["active"]}))?;
            if after["active"]!=first{return Err("Selection was lost".into())}
            for name in ["first","second"]{
                app.get_window(name).ok_or("Missing companion")?.show().map_err(err)?;
                crate::run(&app,name,"shown",json!({}))?;
            }
            let pair=crate::run(&app,"second","state",json!({}))?;
            if pair["tabs"].as_array().map(Vec::len)!=Some(2){return Err("Missing shared strip".into())}
            crate::run(&app,"second","close",json!({}))?;
            Ok(())
        };
        match check(){
            Ok(())=>{println!("OGC desktop smoke passed");app.exit(0)}
            Err(e)=>{eprintln!("Desktop smoke failed: {e}");app.exit(1)}
        }
    });
}
