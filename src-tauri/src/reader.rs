//! Reference URLs stay in private browser views. They never enter Session, settings or traces.
use serde_json::{json,Value};
use std::sync::{LazyLock,Mutex,atomic::{AtomicBool,AtomicU64,Ordering::SeqCst}};
use tauri::{AppHandle,Emitter,Manager,Webview,WebviewUrl,Window,webview::{WebviewBuilder,NewWindowResponse}};
use url::Url;

static DOCKED:AtomicBool=AtomicBool::new(false);
static EPOCH:AtomicU64=AtomicU64::new(0);
static LOADING:LazyLock<Mutex<std::collections::HashSet<String>>>=LazyLock::new(Default::default);
static TITLES:LazyLock<Mutex<std::collections::HashMap<String,String>>>=LazyLock::new(Default::default);
static STATE:LazyLock<Mutex<Reader>>=LazyLock::new(Default::default);
#[derive(Default)]
struct Reader {
    tabs:Vec<String>,
    active:String,
    pin:bool,
    keeper:Option<String>,
    folder:Option<std::path::PathBuf>,
}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn token()->String{format!("ref-{}",uuid::Uuid::new_v4())}
fn host()->&'static str{if DOCKED.load(SeqCst){"main"}else{"reader"}}
pub fn external(u:&Url)->bool{
    crate::browser::custom_url(u) && !matches!(u.host_str(),Some("chatgpt.com"|"accounts.google.com"|"auth.openai.com"|"auth0.openai.com"|"login.live.com"|"login.microsoftonline.com"|"appleid.apple.com"|"account.apple.com"))
        && !u.host_str().is_some_and(|h|h.ends_with(".chatgpt.com"))
}
pub fn emergency(u:&Url)->bool{
    u.as_str()=="about:blank" || (matches!(u.scheme(),"http"|"https") && u.username().is_empty()
        && u.password().is_none() && u.domain().is_some_and(|h|{
            let h=h.trim_end_matches('.');
            h.contains('.') && !h.ends_with(".localhost") && !h.ends_with(".local")
        }))
}

fn address(input:&str)->Result<Url,String>{
    let s=input.trim();
    if s=="about:blank"{return Ok(Url::parse(s).unwrap())}
    if s.contains(':') && !s.starts_with("https://"){return Err("HTTPS".into())}
    let raw=if s.starts_with("https://"){s.to_owned()}else{format!("https://{s}")};
    Url::parse(&raw).ok().filter(external).ok_or("HTTPS".into())
}
fn home(app:&AppHandle)->Url{
    address(crate::settings(app)["browserHome"].as_str().unwrap_or("about:blank"))
        .unwrap_or_else(|_|Url::parse("about:blank").unwrap())
}
static SCALE:AtomicU64=AtomicU64::new(100);
pub fn configure_width(prefs:&Value){
    SCALE.store(prefs["browserWidth"].as_u64().unwrap_or(100).clamp(50,150),SeqCst);
}
fn scaled_panel(width:u32,dpi:f64,scale:u64)->u32{
    let base=(width as f64*0.40).clamp(320.*dpi,680.*dpi).min(width as f64*0.60);
    (base*scale.clamp(50,150) as f64/100.).round() as u32
}
fn panel(width:u32,dpi:f64)->u32{scaled_panel(width,dpi,SCALE.load(SeqCst))}
fn grip(dpi:f64)->u32{(8.*dpi).round() as u32}
pub fn reserved(w:&Window,width:u32,dpi:f64)->u32{
    if w.label()=="main" && DOCKED.load(SeqCst) && !collapsed(){panel(width,dpi)+grip(dpi)}else{0}
}
fn bounds(w:&Window)->Result<tauri::Rect,String>{
    let s=w.inner_size().map_err(err)?;
    let dpi=w.scale_factor().map_err(err)?;
    let dock=w.label()=="main";
    let width=if dock{panel(s.width,dpi)}else{s.width};
    let y=((if dock{120.0}else{76.0})*dpi).round() as u32;
    Ok(tauri::Rect{position:tauri::PhysicalPosition::new((s.width-width) as i32,y as i32).into(),
        size:tauri::PhysicalSize::new(width.max(1),s.height.saturating_sub(y).max(1)).into()})
}
pub fn resize(w:&Window){
    if w.label()!=host() || w.is_minimized().unwrap_or(false){return}
    if let Ok(area)=bounds(w){
        for view in w.webviews().into_iter().filter(|v|v.label().starts_with("ref-")){
            let _=view.set_bounds(area.clone());
        }
    }
}
fn refresh(app:&AppHandle){
    for label in ["main","reader"]{let _=app.emit_to(label,"references-changed",());}
}
fn ensure_window(app:&AppHandle)->Result<Window,String>{
    if app.get_window("reader").is_none(){
        tauri::WebviewWindowBuilder::new(app,"reader",WebviewUrl::App("index.html?reader".into()))
            .title("Open GPT Companion · Companion Browser").inner_size(820.,680.).min_inner_size(360.,320.)
            .decorations(false).visible(false).center().build().map_err(err)?;
    }
    app.get_window("reader").ok_or("Reference window unavailable".into())
}
fn fresh_dir(app:&AppHandle)->Result<std::path::PathBuf,String>{
    let dir=app.path().app_local_data_dir().map_err(err)?.join("private-references").join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&dir).map_err(err)?;
    Ok(dir)
}
pub fn sweep(app:&AppHandle){
    if let Ok(base)=app.path().app_local_data_dir(){
        if let Ok(entries)=std::fs::read_dir(base.join("private-references")){
            for e in entries.flatten(){
                if e.file_type().is_ok_and(|t|t.is_dir()) && uuid::Uuid::parse_str(&e.file_name().to_string_lossy()).is_ok(){
                    let _=std::fs::remove_dir_all(e.path());
                }
            }
        }
    }
}

fn root_window(app:&AppHandle)->Result<Window,String>{
    app.get_window(host()).ok_or("Reference host unavailable".into())
}

impl Reader{
    fn view(&mut self,app:&AppHandle,w:&Window,url:Option<Url>)->Result<Webview,String>{
        if self.folder.is_none(){self.folder=Some(fresh_dir(app)?)}
        let demo=*crate::diagnostics::DEMO;
        let url_for_zoom=url.is_some();
        let page=match url{
            Some(_) if demo=>WebviewUrl::App("demo.html".into()),
            Some(u)=>WebviewUrl::External(u),
            None=>WebviewUrl::External("about:blank".parse().unwrap()),
        };
        let a=app.clone();
        let key=token();
        let builder=WebviewBuilder::new(key.clone(),page).zoom_hotkeys_enabled(cfg!(windows));
        #[cfg(not(windows))]
        let builder=builder.initialization_script(include_str!("reader_zoom.js"));
        #[cfg(not(windows))]
        let zoom_app=app.clone();
        let builder=builder
            .incognito(true)
            .data_directory(self.folder.clone().unwrap())
            .disable_drag_drop_handler()
            .on_navigation(move |u|{
                #[cfg(not(windows))]
                if u.scheme()=="ogc-zoom" {
                    // Only the originating reference can be scaled. No remote IPC permissions.
                    let op=match u.host_str(){Some("in")=>"in",Some("out")=>"out",Some("reset")=>"reset",_=>return false};
                    if let Some(v)=zoom_app.get_webview(&key) {
                        let _=crate::zoom::command(&v,op,&crate::settings(&zoom_app));
                    }
                    return false
                }
                u.as_str()=="about:blank" || if demo{
                matches!(u.host_str(),Some("localhost"|"tauri.localhost")) && u.path()=="/demo.html"
            }else{external(u)}})
            .on_new_window(move|u,_|{
                if !demo && external(&u){open(&a,u);}
                NewWindowResponse::Deny
            })
            .on_page_load(|view,event|{
                let mut loading=LOADING.lock().unwrap();
                if event.event()==tauri::webview::PageLoadEvent::Started{
                    loading.insert(view.label().to_owned());
                }else{loading.remove(view.label());}
                drop(loading);
                refresh(view.app_handle())
            })
            .on_document_title_changed(|view,title|{
                TITLES.lock().unwrap().insert(view.label().to_string(),title.chars().take(100).collect());
                refresh(view.app_handle())
            });
        let v=w.add_child(builder,tauri::PhysicalPosition::new(-8,-8),tauri::PhysicalSize::new(1u32,1u32)).map_err(err)?;
        let _=v.hide();
        if url_for_zoom {let _=crate::zoom::init(&v,&crate::settings(app));}
        Ok(v)
    }
    fn sync(&self,app:&AppHandle,foreground:bool)->Result<(),String>{
        let w=root_window(app)?;
        let dock=DOCKED.load(SeqCst);
        let covered=dock && (collapsed()||app.state::<crate::State>().0.lock().unwrap().panels[0]);
        let area=bounds(&w)?;
        for id in &self.tabs{
            let Some(v)=app.get_webview(id) else{continue};
            if id!=&self.active || covered{let _=v.hide();continue}
            if v.window().label()!=w.label(){
                v.hide().map_err(err)?;
                v.reparent(&w).map_err(err)?;
            }
            v.set_bounds(area.clone()).map_err(err)?;
            v.show().map_err(err)?;
        }
        if foreground{
            if w.is_minimized().unwrap_or(false){let _=w.unminimize();}
            crate::shell::geometry::show(&w).map_err(err)?;
            let _=w.set_focus();
            if !covered{if let Some(v)=app.get_webview(&self.active){let _=v.set_focus();}}
        }
        Ok(())
    }
    fn dock(&self,app:&AppHandle,on:bool)->Result<(),String>{
        let main=app.get_window("main").ok_or("Missing main window")?;
        if on{
            if crate::run(app,"main","state",json!({}))?["active"]==""{
                crate::run(app,"main","shown",json!({}))?;
            }

            let size=main.inner_size().map_err(err)?.to_logical::<f64>(main.scale_factor().map_err(err)?);
            if size.width<760.{main.set_size(tauri::LogicalSize::new(900.,size.height)).map_err(err)?;}
        }
        let prev=DOCKED.swap(on,SeqCst);
        crate::browser::resize_chat(&main);
        if !self.tabs.is_empty(){
            if let Err(e)=self.sync(app,true){
                DOCKED.store(prev,SeqCst);
                crate::browser::resize_chat(&main);
                if !prev{let _=main.set_min_size(Some(tauri::LogicalSize::new(360.,320.)));}
                let _=self.sync(app,false);
                return Err(e)
            }
        }
        if !on{let _=main.set_min_size(Some(tauri::LogicalSize::new(360.,320.)));}
        if on{if let Some(w)=app.get_window("reader"){let _=w.hide();}}
        Ok(())
    }
    fn release(&mut self,app:&AppHandle){
        if let Some(v)=self.keeper.take().and_then(|id|app.get_webview(&id)){let _=v.close();}
        if let Some(dir)=self.folder.take(){
            std::thread::spawn(move||{
                for _ in 0..10{
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    if std::fs::remove_dir_all(&dir).is_ok() || !dir.exists(){break}
                }
            });
        }
    }

    fn close(&mut self,app:&AppHandle,tab:Option<&str>,keep:bool)->Result<(),String>{
        let last=tab.is_none()||self.tabs.len()==1;
        if tab.is_some_and(|id|!self.tabs.iter().any(|t|t==id)){return Err("Unknown reference".into())}
        let settings=crate::settings(app);
        let warm=cfg!(windows)&&last&&keep&&settings["referenceCache"]==true&&settings["references"]==true;
        if warm && !self.tabs.is_empty() && self.keeper.is_none(){
            if let Some(w)=app.get_window("reader"){
                self.keeper=self.view(app,&w,None).ok().map(|v|v.label().to_string());
            }
        }
        let pos=self.tabs.iter().position(|v|v==&self.active).unwrap_or_default();
        self.tabs.retain(|id|{
            if tab.is_some_and(|wanted|wanted!=id){return true}
            crate::zoom::forget(id);
            if let Some(v)=app.get_webview(id){let _=v.hide();let _=v.close();}
            TITLES.lock().unwrap().remove(id);
            LOADING.lock().unwrap().remove(id);
            false
        });
        if !self.tabs.is_empty(){
            if !self.tabs.contains(&self.active){self.active=self.tabs[pos.min(self.tabs.len()-1)].clone();}
            return self.sync(app,false)
        }
        self.active.clear();
        configure_width(&settings);
        if let Some(w)=app.get_window("reader"){let _=w.hide();}
        if DOCKED.load(SeqCst){self.dock(app,false)?;}
        COLLAPSED.store(false,SeqCst);
        AUTO.store(false,SeqCst);
        let epoch=EPOCH.fetch_add(1,SeqCst)+1;
        let clean=warm && self.keeper.as_ref().and_then(|k|app.get_webview(k))
            .is_some_and(|v|crate::browser::clear_reference(&v).is_ok());
        if clean {
            let hours=settings["cacheHours"].as_u64().unwrap_or(1).clamp(1,24);
            let a=app.clone();
            std::thread::spawn(move||{
                std::thread::sleep(std::time::Duration::from_secs(hours*3600));
                let mut state=STATE.lock().unwrap();
                if EPOCH.load(SeqCst)==epoch && state.tabs.is_empty(){state.release(&a)}
            });
        }else{self.release(app)}
        Ok(())
    }
    fn state(&self,app:&AppHandle)->Value{
        let tabs=self.tabs.iter().filter_map(|id|{
            let v=app.get_webview(id)?;
            let address=v.url().ok().filter(external).map(|u|u.to_string()).unwrap_or_else(||"about:blank".into());
            let title=TITLES.lock().unwrap().get(id).cloned();
            Some(json!({"id":id,"address":address,"title":title,"loading":LOADING.lock().unwrap().contains(id)}))
        }).collect::<Vec<_>>();
        let prefs=crate::settings(app);
        json!({"language":prefs["language"],"enabled":prefs["references"]==true,"scale":SCALE.load(SeqCst),"active":self.active,"tabs":tabs,"docked":DOCKED.load(SeqCst),"collapsed":collapsed(),
            "maximized":app.get_window("reader").is_some_and(|w|w.is_maximized().unwrap_or(false)),
            "hardReload":cfg!(windows),"pin":self.pin,"dark":prefs["dark"],"it":prefs["language"]=="it","demo":*crate::diagnostics::DEMO})
    }
}
static COLLAPSED:AtomicBool=AtomicBool::new(false);
static AUTO:AtomicBool=AtomicBool::new(false);
fn collapsed()->bool{COLLAPSED.load(SeqCst)||AUTO.load(SeqCst)}
fn layout(app:&AppHandle){
    let a=app.clone();
    tauri::async_runtime::spawn_blocking(move||{
        let state=STATE.lock().unwrap();
        if DOCKED.load(SeqCst){
            if let Some(w)=a.get_window("main"){crate::browser::resize_chat(&w);}
            let _=state.sync(&a,false);
        }
        refresh(&a);
    });
}
pub fn automatic(app:&AppHandle,on:bool){
    if on && (!DOCKED.load(SeqCst) || crate::settings(app)["collapseOnSide"]!=true){return}
    if AUTO.swap(on,SeqCst)!=on{layout(app)}
}
pub fn panel_changed(app:&AppHandle){
    if DOCKED.load(SeqCst){layout(app)}
}
pub fn close_all(app:&AppHandle,keep:bool){
    let app=app.clone();
    tauri::async_runtime::spawn_blocking(move||{
        let _=STATE.lock().unwrap().close(&app,None,keep);
        refresh(&app);
    });
}
pub fn saved(app:&AppHandle,old:&Value,p:&Value){
    if old["browserWidth"]!=p["browserWidth"]{configure_width(p);layout(app)}
    if p["references"]!=true{close_all(app,false)}
    else if old["referenceCache"]!=p["referenceCache"]||old["cacheHours"]!=p["cacheHours"]{
        let a=app.clone();
        tauri::async_runtime::spawn_blocking(move||{
            let mut s=STATE.lock().unwrap();
            if s.tabs.is_empty(){s.release(&a)}
        });
    }
    if p["collapseOnSide"]!=true{automatic(app,false)}
    refresh(app);
}

pub fn show(app:&AppHandle){
    let a=app.clone();
    tauri::async_runtime::spawn_blocking(move||{
        if crate::settings(&a)["references"]!=true{return}
        let s=STATE.lock().unwrap();
        if s.tabs.is_empty(){drop(s);open(&a,home(&a));return}
        COLLAPSED.store(false,SeqCst);
        AUTO.store(false,SeqCst);
        if let Some(w)=a.get_window("main"){crate::browser::resize_chat(&w);}
        let _=s.sync(&a,true);
        refresh(&a);
    });
}
pub fn open(app:&AppHandle,u:Url){
    if u.as_str()!="about:blank" && !external(&u){return}
    let app=app.clone();
    tauri::async_runtime::spawn_blocking(move||{
        let mut s=STATE.lock().unwrap();
        if crate::settings(&app)["references"]!=true{
            if external(&u) && !*crate::diagnostics::DEMO{let _=open::that_detached(u.as_str());}
            return
        }
        let run=||->Result<(),String>{
            ensure_window(&app)?;
            let w=root_window(&app)?;
            let v=s.view(&app,&w,Some(u))?;
            EPOCH.fetch_add(1,SeqCst);
            if let Some(old)=s.keeper.take().and_then(|key|app.get_webview(&key)){let _=old.close();}
            s.active=v.label().to_owned();
            let id=s.active.clone();
            s.tabs.push(id);
            COLLAPSED.store(false,SeqCst);
            AUTO.store(false,SeqCst);
            if DOCKED.load(SeqCst){crate::browser::resize_chat(&w);}
            s.sync(&app,true)
        };
        if run().is_err(){let _=app.emit("shell-error","Could not open private reference");}
        refresh(&app);
    });
}

#[tauri::command]
pub async fn reference_action(webview:Webview,action:String,id:String)->Result<Value,String>{
    let win=webview.label().to_owned();
    if !matches!(win.as_str(),"reader"|"main") || webview.window().label()!=win{return Err("Unauthorized".into())}
    let app=webview.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move||{
        let mut s=STATE.lock().unwrap();
        if app.try_state::<crate::State>().is_none(){return Err("Starting".into())}
        if action=="state"{return Ok(s.state(&app))}
        if win=="main" && matches!(action.as_str(),"panel"|"window"){
            if crate::settings(&app)["references"]!=true{return Err("Browser disabled".into())}
            let dock=action=="panel";
            if s.tabs.is_empty(){
                let w=ensure_window(&app)?;
                let v=s.view(&app,&w,Some(home(&app)))?;
                EPOCH.fetch_add(1,SeqCst);
                if let Some(old)=s.keeper.take().and_then(|key|app.get_webview(&key)){let _=old.close();}
                s.active=v.label().to_owned();
                let key=s.active.clone();
                s.tabs.push(key);
            }
            COLLAPSED.store(false,SeqCst);
            AUTO.store(false,SeqCst);
            if DOCKED.load(SeqCst)!=dock{s.dock(&app,dock)?}else{s.sync(&app,true)?}
            refresh(&app);
            return Ok(s.state(&app))
        }
        if win!=host() || s.tabs.is_empty(){return Err("Inactive window".into())}
        if action=="zoom-menu"{
            drop(s);
            return crate::shell::popup::open(&app,&win,serde_json::from_str(&id).map_err(err)?)
        }
        if action=="zoom"{
            let input:Value=serde_json::from_str(&id).map_err(err)?;
            let key=input["id"].as_str().ok_or("Missing tab")?;
            if !s.tabs.iter().any(|t|t==key){return Err("Missing tab".into())}
            return crate::zoom::command(&app.get_webview(key).ok_or("Missing tab")?,input["op"].as_str().unwrap_or(""),&crate::settings(&app))
        }
        let active=app.get_webview(&s.active).ok_or("Missing reference")?;
        match action.as_str(){
            "select" if s.tabs.contains(&id)=>{s.active=id;s.sync(&app,true)?;}
            "close"=>s.close(&app,Some(&id),true)?,
            "close-all"=>s.close(&app,None,true)?,
            "pin" if win=="reader"=>{
                root_window(&app)?.set_always_on_top(!s.pin).map_err(err)?;
                s.pin=!s.pin;
            }
            "dock"=>{
                AUTO.store(false,SeqCst);
                COLLAPSED.store(false,SeqCst);
                s.dock(&app,win!="main")?;
            }
            "width" if win=="main" && !collapsed()=>{
                let scale=id.parse::<u64>().map_err(err)?.clamp(50,150);
                SCALE.store(scale,SeqCst);
                let w=root_window(&app)?;
                crate::browser::resize_chat(&w);
                resize(&w);
                return Ok(s.state(&app))
            }
            "collapse" if win=="main"=>{
                let hide=!collapsed();
                AUTO.store(false,SeqCst);
                COLLAPSED.store(hide,SeqCst);
                crate::browser::resize_chat(&root_window(&app)?);
                s.sync(&app,false)?;
            }
            "external" if !*crate::diagnostics::DEMO=>{
                let u=active.url().map_err(err)?;
                if external(&u){open::that_detached(u.as_str()).map_err(err)?;}
            }
            "new"=>open(&app,home(&app)),
            "navigate"=>{
                let u=address(&id)?;
                if !*crate::diagnostics::DEMO{active.navigate(u).map_err(err)?;}
            }
            "minimize" if win=="reader"=>root_window(&app)?.minimize().map_err(err)?,
            "maximize" if win=="reader"=>{
                let w=root_window(&app)?;
                if w.is_maximized().map_err(err)?{w.unmaximize()}else{w.maximize()}.map_err(err)?;
            }
            #[cfg(windows)]
            "reload-menu"=>{
                let input:Value=serde_json::from_str(&id).map_err(err)?;
                if input["tab"]!=s.active{return Err("Tab changed".into())}
                drop(s);
                let lang=crate::i18n::index(crate::settings(&app)["language"].as_str().unwrap_or("en"));
                let menu=json!({"x":input["x"],"y":input["y"],"items":[
                    {"icon":"reload","text":crate::i18n::tr(lang,"Hard reload","Ricarica ignorando la cache")},
                    {"icon":"delete","text":crate::i18n::tr(lang,"Clear cache and hard reload","Svuota cache e ricarica")}
                ]});
                let choice=crate::shell::popup::open(&app,&win,menu)?;
                let current=STATE.lock().unwrap();
                if (choice==0||choice==1)&&current.active==active.label()&&win==host(){
                    drop(current);
                    crate::browser::hard_reload_reference(&active,choice==1)?;
                }else{drop(current);}
                return Ok(STATE.lock().unwrap().state(&app))
            }
            "stop"=>{
                active.eval("window.stop()").map_err(err)?;
                LOADING.lock().unwrap().remove(active.label());
            }
            "back"=>active.eval("history.back()").map_err(err)?,
            "forward"=>active.eval("history.forward()").map_err(err)?,
            "reload"=>active.reload().map_err(err)?,
            _=>return Err("Unknown reference action".into())
        }
        refresh(&app);
        Ok(s.state(&app))
    }).await.map_err(err)?
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn restrict_private_and_emergency_navigation(){
        for value in ["javascript:void(0)","file:///tmp/demo","https://tauri.localhost/","http://127.0.0.1/","https://user@example.com"]{
            let u=Url::parse(value).unwrap();
            assert!(!emergency(&u) && !external(&u));
        }
        for value in ["https://accounts.google.com/","https://chatgpt.com/c/test","about:blank"]{
            let u=Url::parse(value).unwrap();
            assert!(emergency(&u) && !external(&u));
        }
        assert!(external(&Url::parse("https://example.org/article").unwrap()));
    }
    #[test]
    fn browser_addresses(){
        assert_eq!(address(" example.org/path ").unwrap().as_str(),"https://example.org/path");
        assert!(address("about:blank").is_ok());
        for s in ["data:,hi","javascript:alert(1)","https://tauri.localhost/","http://example.org","https://chatgpt.com","file:///tmp/x",""]{
            assert!(address(s).is_err());
        }
    }
    #[test]
    fn panel_uses_physical_pixels(){
        assert_eq!(scaled_panel(900,1.,0),180);
        assert_eq!(scaled_panel(900,1.,999),540);
        assert_eq!(scaled_panel(3200,2.,150),1920);
        assert_eq!(panel(900,1.),360);
        assert_eq!(panel(3200,2.),1280);
        assert_eq!(panel(2100,1.),680);
    }
}
