use crate::{State,Outcome,NAMES,snapshot,run,shell,i18n};
use serde_json::{Value,json};
use std::{path::{Path,PathBuf},sync::Mutex,time::Duration,io::Read};
use tauri::{Manager,AppHandle,Webview,WebviewWindowBuilder,WebviewUrl};

#[path="file_menu.rs"]
pub mod menu;

const MAX:u64=512*1024*1024;
#[derive(Clone)]
struct Choice{win:usize,id:String,profile:String,temporary:bool,url:Option<String>}
struct Offer{token:String,path:PathBuf,choices:Vec<Choice>,data:Value}
static ACTIVE:Mutex<Option<String>>=Mutex::new(None);
fn active(token:&str)->bool{ACTIVE.lock().unwrap().as_deref()==Some(token)}
static PENDING:Mutex<Option<Offer>>=Mutex::new(None);

fn acceptable(path:&Path)->bool{
    let Some(s)=path.to_str() else{return false};
    #[cfg(windows)]
    if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_))) || s[2..].contains(':'){return false}
    path.is_absolute() && !s.starts_with("//") && !s.chars().any(|c|c.is_control()||matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')) &&
    path.file_name().is_some() && !path.components().any(|c|matches!(c,std::path::Component::ParentDir))
}
fn read(path:&Path)->Option<std::fs::File>{
    if !acceptable(path){return None}
    for p in path.ancestors(){
        let meta=p.symlink_metadata().ok()?;
        #[cfg(windows)]
        if std::os::windows::fs::MetadataExt::file_attributes(&meta)&0x400!=0{return None}
        if meta.is_symlink() || (p==path && (!meta.is_file() || meta.len()>MAX)){return None}
    }
    let file=std::fs::File::open(path).ok()?;
    let meta=file.metadata().ok()?;
    (meta.is_file() && (1..=MAX).contains(&meta.len())).then_some(file)
}
fn target(flag:&str)->Option<Option<usize>>{
    match flag{
        "--ogc-ask-main"=>Some(Some(0)),
        "--ogc-ask-first"=>Some(Some(1)),
        "--ogc-ask-second"=>Some(Some(2)),
        "--ogc-send"=>Some(None),
        _=>None
    }
}
pub fn cancel(){PENDING.lock().unwrap().take(); ACTIVE.lock().unwrap().take();}
pub fn offer(a:&AppHandle,args:&[String]){
    let Some(dst)=args.get(1).and_then(|v|target(v)) else{return};
    let s=a.state::<State>().0.lock().unwrap().clone();
    if s.prefs["fileIntegration"]!=true || *crate::diagnostics::DEMO{return}
    if let Some(w)=a.get_window("files"){let _=w.set_focus();return}
    let path=PathBuf::from(args.get(2).cloned().unwrap_or_default());
    let mut choices=Vec::new();
    let mut rows=Vec::new();
    let lang=i18n::index(s.prefs["language"].as_str().unwrap_or("en"));
    for (i,win) in NAMES.iter().enumerate(){
        if (i==2 && s.prefs["secondEnabled"]==false) || dst.is_some_and(|d|d!=i){continue}
        let mut tabs=if dst.is_some() || s.tabs.is_empty(){vec![json!({"id":"","account":s.prefs["account"],"temporary":s.prefs["temporary"],"title":if s.prefs["temporary"]==true{i18n::tr(lang,"New temporary chat","Nuova chat temporanea")}else{i18n::tr(lang,"New chat","Nuova chat")}})]}
            else{snapshot(a,&s,i)["tabs"].as_array().cloned().unwrap_or_default()};
        tabs.sort_by_key(|t|t["selectedIn"]!=*win);
        for tab in tabs{
            if tab["selectedIn"].is_string() && tab["selectedIn"]!=*win{continue}
            if i==2 && tab["selectedIn"].is_null() && dst.is_none() && !s.tabs.is_empty(){continue}
            let id=tab["id"].as_str().unwrap_or_default().to_owned();
            let url=a.get_webview(&id).and_then(|v|v.url().ok()).map(String::from);
            rows.push(json!({"index":choices.len(),"win":win,"active":tab["selectedIn"]==*win,"account":tab["account"],"title":tab["title"]}));
            choices.push(Choice{win:i,id,profile:tab["account"].as_str().unwrap_or_default().into(),temporary:tab["temporary"]==true,url});
        }
    }
    let token=uuid::Uuid::new_v4().to_string();
    let valid=args.len()==3 && acceptable(&path) && !rows.is_empty();
    let data=json!({"token":token,"valid":valid,"file":if valid{path.to_str()}else{None},"language":s.prefs["language"],"theme":s.prefs["dark"],"ask":dst.is_some(),"rows":rows});
    {
        let mut pending=PENDING.lock().unwrap();
        if pending.is_some(){return}
        *pending=Some(Offer{token,path,choices,data});
    }
    if WebviewWindowBuilder::new(a,"files",WebviewUrl::App("index.html?files".into()))
        .title("Open GPT Companion").inner_size(474.,if dst.is_some(){376.}else{560.}).center()
        .decorations(false).always_on_top(true).resizable(false).build().is_err(){cancel()}
}

#[tauri::command]
pub async fn file_action(webview:Webview,action:String,token:String,index:usize)->Outcome{
    if webview.label()!="files" || webview.window().label()!="files"{return Err("Denied".into())}
    let a=webview.app_handle().clone();
    if action=="close"{cancel();webview.window().destroy().map_err(|e|e.to_string())?;return Ok(Value::Null)}
    let offer={
        let mut p=PENDING.lock().unwrap();
        let offer=p.as_ref().ok_or("Expired")?;
        if action=="list"{return Ok(offer.data.clone())}
        if token!=offer.token || action!="attach" || offer.data["valid"]!=true{return Err("Expired".into())}
        *ACTIVE.lock().unwrap()=Some(token.clone());
        p.take().unwrap()
    };
    let result=tauri::async_runtime::spawn_blocking(move||deliver(&a,offer,index)).await.map_err(|_|"Unavailable")?;
    let mut current=ACTIVE.lock().unwrap();
    if current.as_deref()==Some(&token){current.take();}
    result
}
fn evaluate(v:&Webview,js:String,timeout:Duration)->bool{
    let (tx,rx)=std::sync::mpsc::channel();
    v.eval_with_callback(js,move|r|{let _=tx.send(r);}).is_ok() &&
        rx.recv_timeout(timeout).as_deref()==Ok("true")
}
fn deliver(a:&AppHandle,offer:Offer,index:usize)->Outcome{
    use base64::{Engine,engine::general_purpose::STANDARD};
    let c=offer.choices.get(index).ok_or("Destination")?;
    let i=c.win;
    let win=NAMES[i];
    let state=a.state::<State>();
    let s=state.0.lock().unwrap().clone();
    if s.prefs["fileIntegration"]!=true || s.panels[i] || (i==2 && s.prefs["secondEnabled"]==false){return Err("Unavailable".into())}
    let ask=c.id.is_empty();
    if ask && (s.prefs["account"]!=c.profile || (s.prefs["temporary"]==true)!=c.temporary){return Err("Changed".into())}
    if !ask && (!s.group(i).any(|t|t.id==c.id && t.account==c.profile) ||
        s.selected.iter().enumerate().any(|(j,id)|j!=i && id==&c.id)){return Err("Changed".into())}
    let mut file=read(&offer.path).ok_or("File")?;
    if !active(&offer.token){return Err("Cancelled".into())}
    let r=run(a,win,if ask{"new"}else{"select"},json!({"id":c.id,"temporary":c.temporary}))?;
    let id=r["active"].as_str().ok_or("Unavailable")?;
    if !ask && id!=c.id{return Err("Changed".into())}
    shell::toggle(a,win,true);
    let lang=i18n::index(s.prefs["language"].as_str().unwrap_or("en"));
    let prompt=if ask && offer.data["ask"]==true{i18n::tr(lang,"Summarize this file and highlight the key points.","Riassumi questo file ed evidenzia i punti principali.")}else{""};
    let deadline=std::time::Instant::now()+Duration::from_secs(15);
    while std::time::Instant::now()<deadline{
        std::thread::sleep(Duration::from_millis(180));
        if !active(&offer.token){return Err("Cancelled".into())}
        let current=state.0.lock().unwrap().clone();
        if current.prefs["fileIntegration"]!=true || current.selected[i]!=id || !current.group(i).any(|t|t.id==id && t.account==c.profile){break}
        let Some(v)=a.get_webview(id) else{continue};
        let Ok(url)=v.url() else{continue};
        if v.window().label()!=win || url.origin().ascii_serialization()!="https://chatgpt.com"{continue}
        if ask && (url.path()!="/" || (c.temporary && !url.query_pairs().any(|(k,v)|k=="temporary-chat"&&v=="true"))){continue}
        if !ask && c.url.as_deref().is_some_and(|u|u!="about:blank" && u!=url.as_str()){continue}
        let script=include_str!("attach.js");
        let probe=json!({"url":url.as_str(),"prompt":prompt});
        if !evaluate(&v,format!("({script})({probe})"),deadline.saturating_duration_since(std::time::Instant::now()).min(Duration::from_secs(1))){continue}
        if !active(&offer.token){return Err("Cancelled".into())}
        let _=tauri::Emitter::emit_to(a,"files","file-ready",offer.token.clone());
        let token=&offer.token;
        let size=file.metadata().map_err(|_|"File")?.len();
        let mut buf=vec![0u8;1024*1024];
        let mut offset=0;
        while offset<size && size<=MAX && active(token){
            let current=state.0.lock().unwrap().clone();
            if current.prefs["fileIntegration"]!=true || current.selected[i]!=id || v.window().label()!=win ||
                v.url().ok().as_ref()!=Some(&url){break}
            let count=(size-offset).min(buf.len() as u64) as usize;
            if file.read_exact(&mut buf[..count]).is_err(){break}
            let payload=json!({"url":url.as_str(),"token":token,"offset":offset,"size":size,
                "name":offer.path.file_name().and_then(|f|f.to_str()),"prompt":prompt,"bytes":STANDARD.encode(&buf[..count])});
            if !active(token) || !evaluate(&v,format!("({script})({payload})"),Duration::from_secs(5)){break}
            offset+=count as u64;
        }
        if offset==size && size>0{return Ok(json!(true))}
        let _=v.eval(format!("delete window['ogc-{}']",token));
        return Err("Interrupted".into())
    }
    Err("Composer".into())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn file_flags_and_paths(){
        assert_eq!(target("--ogc-ask-second"),Some(Some(2)));
        assert_eq!(target("--ogc-send"),Some(None));
        assert_eq!(target("--ogc-main"),None);
        for path in ["relative","//server/share/file",r"\\server\secret",r"C:\a:b","/tmp/../a","/tmp/a\u{202e}txt"]{assert!(!acceptable(Path::new(path)))}
        assert!(acceptable(&std::env::current_exe().unwrap()));
        assert!(read(&std::env::temp_dir()).is_none());
    }
}
