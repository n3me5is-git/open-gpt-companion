//! One reusable, local-only menu above the native chat surfaces.
use serde_json::{json,Value};
use std::sync::{Mutex,mpsc,atomic::{AtomicU64,Ordering}};
use tauri::{Manager,AppHandle,Emitter,Webview,WebviewWindowBuilder,WebviewUrl,PhysicalPosition,PhysicalSize};
static NEXT:AtomicU64=AtomicU64::new(1);
static CREATE:Mutex<()>=Mutex::new(());
struct Pending{spec:Value,answer:mpsc::Sender<Value>}
static MENU:Mutex<Option<Pending>>=Mutex::new(None);
fn err(e:impl std::fmt::Display)->String{e.to_string()}

pub fn cancel(app:&AppHandle){
    let old=MENU.lock().unwrap().take();
    if let Some(p)=old {
        if let Some(w)=app.get_window("commands"){let _=w.hide();}
        let _=p.answer.send(Value::Null);
    }
}
pub fn open(app:&AppHandle,win:&str,data:Value)->Result<Value,String>{
    let items=data["items"].as_array().ok_or("Missing items")?;
    if items.is_empty() || items.len()>40{return Err("Invalid menu".into())}
    let (tx,rx)=mpsc::channel();
    {
        let _create=CREATE.lock().unwrap();
        cancel(app);
        let owner=app.get_window(win).ok_or("Missing window")?;
        let origin=owner.inner_position().map_err(err)?;
        let dpi=owner.scale_factor().map_err(err)?;
        let screen=owner.current_monitor().map_err(err)?.ok_or("Missing display")?;
        let area=screen.work_area();
        let px=|v:f64|(v*dpi).round() as i32;
        let width=px(if data["finder"].is_array(){440.}else if items.len()==2 && items[0]["icon"]=="reload"{292.}else if items.len()==2{248.}else{298.}).min(area.size.width as i32);
        let x=origin.x+px(data["x"].as_f64().unwrap_or_default())-if data["right"]==true{width}else{0};
        let y=origin.y+px(data["y"].as_f64().unwrap_or_default()+4.);
        let x=x.clamp(area.position.x,area.position.x+area.size.width as i32-width);
        let cap=px(550.).min(area.size.height as i32-12).max(1);
        if app.get_window("commands").is_none(){
            WebviewWindowBuilder::new(app,"commands",WebviewUrl::App("index.html?commands".into()))
              .title("Open GPT Companion menu").decorations(false).visible(false).skip_taskbar(true)
              .always_on_top(true).resizable(false).shadow(true).inner_size(298.,90.)
              .build().map_err(err)?;
        }
        let prefs=crate::settings(app);
        let spec=json!({"token":NEXT.fetch_add(1,Ordering::Relaxed),"items":items,"language":prefs["language"],"finder":data["finder"],"it":prefs["language"]=="it","dark":prefs["dark"],
          "x":x,"y":y,"width":width,"top":area.position.y+6,"bottom":area.position.y+area.size.height as i32-6,
          "cap":cap,"dpi":dpi});
        *MENU.lock().unwrap()=Some(Pending{spec,answer:tx});
        app.emit_to("commands","menu-ready",()).map_err(err)?;
    }
    Ok(rx.recv().unwrap_or(Value::Null))
}

#[tauri::command]
pub async fn menu_input(webview:Webview,action:String,token:u64,value:i32)->Result<Value,String>{
    if webview.label()!="commands" || webview.window().label()!="commands"{return Err("Unauthorized".into())}
    let w=webview.window();
    let _guard=CREATE.lock().unwrap();
    let mut slot=MENU.lock().unwrap();
    let Some(p)=slot.as_ref() else{return Ok(Value::Null)};
    if action=="read"{return Ok(p.spec.clone())}
    if p.spec["token"]!=token{return Ok(Value::Null)}
    if action=="show"{
        let n=|key:&str|p.spec[key].as_i64().unwrap_or_default() as i32;
        let height=((value as f64*p.spec["dpi"].as_f64().unwrap_or(1.)).ceil() as i32).clamp(1,n("cap"));
        let y=n("y").clamp(n("top"),(n("bottom")-height).max(n("top")));
        let pos=PhysicalPosition::new(n("x"),y);
        let size=PhysicalSize::new(n("width") as u32,height as u32);
        drop(slot);
        let present=||->tauri::Result<()>{
            w.set_position(pos)?;
            w.set_size(size)?;
            w.show()?;
            w.set_focus()
        };
        if let Err(e)=present(){cancel(w.app_handle());return Err(err(e))}
    }else if action=="choose"{
        let p=slot.take().unwrap();
        drop(slot);
        let _=w.hide();
        let _=p.answer.send(if value<0{Value::Null}else{json!(value)});
    }
    Ok(Value::Null)
}
