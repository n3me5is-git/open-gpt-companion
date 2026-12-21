//! A native popup floats above the child WebView2 without hiding it.
use serde_json::{json,Value};
use tauri::{AppHandle,Manager};
use windows_sys::Win32::{Foundation::POINT,Graphics::Gdi::ClientToScreen,UI::WindowsAndMessaging::*};

pub fn open(app:&AppHandle,win:&str,data:Value)->Result<Value,String>{
    let w=app.get_window(win).ok_or("Missing window")?;
    let (tx,rx)=std::sync::mpsc::channel();
    app.run_on_main_thread(move ||{
        let result=(||->Option<usize>{
            let h=w.hwnd().ok()?.0;
            let scale=w.scale_factor().ok()?;
            let items=data["items"].as_array()?;
            if items.is_empty() || items.len()>32{return None}
            let mut p=POINT{x:(data["x"].as_f64()?*scale).round() as i32,y:(data["y"].as_f64()?*scale).round() as i32};
            unsafe{
                if ClientToScreen(h,&mut p)==0{return None}
                let menu=CreatePopupMenu();
                if menu.is_null(){return None}
                for (i,item) in items.iter().enumerate(){
                    let text=item["text"].as_str().unwrap_or("");
                    let flags=if text.is_empty(){MF_SEPARATOR}else if item["disabled"]==true {MF_GRAYED}else{MF_STRING};
                    let wide:Vec<_>=text.replace('&',"&&").encode_utf16().chain([0]).collect();
                    if AppendMenuW(menu,flags,i+1,wide.as_ptr())==0{DestroyMenu(menu);return None}
                }
                let align=if data["right"]==true {TPM_RIGHTALIGN}else{TPM_LEFTALIGN};
                let id=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_NONOTIFY|TPM_RIGHTBUTTON|align,p.x,p.y,0,h,std::ptr::null());
                DestroyMenu(menu);
                (id as usize).checked_sub(1)
            }
        })();
        let _=tx.send(result);
    }).map_err(|e|e.to_string())?;
    rx.recv().map(|v|json!(v)).map_err(|e|e.to_string())
}
