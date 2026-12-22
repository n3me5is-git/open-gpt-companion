//! Only the local application shell can request an update.
use tauri::{Manager,Emitter,AppHandle};
use tauri_plugin_updater::UpdaterExt;
use std::sync::Mutex;
static OFFER:Mutex<Option<String>>=Mutex::new(None);
static LOCK:Mutex<()>=Mutex::new(());
pub fn supported()->bool{cfg!(target_os="macos") || std::env::var_os("APPIMAGE").is_some()}
pub fn available()->Option<String>{OFFER.lock().unwrap().clone()}
fn latest(a:&AppHandle)->Result<Option<tauri_plugin_updater::Update>,String>{
    if !supported() || *crate::diagnostics::DEMO{return Err("Unsupported update mode".into())}
    let updater=a.updater().map_err(|e|e.to_string())?;
    tauri::async_runtime::block_on(updater.check()).map_err(|e|e.to_string())
}
pub fn check(a:&AppHandle)->Result<(),String>{
    if !supported(){return Ok(())}
    let _guard=LOCK.try_lock().map_err(|_|"Update busy")?;
    *OFFER.lock().unwrap()=latest(a)?.map(|v|v.version);
    let _=a.emit("refresh",());
    Ok(())
}
pub fn install(a:&AppHandle,version:&str)->Result<(),String>{
    let _guard=LOCK.try_lock().map_err(|_|"Update busy")?;
    if available().as_deref()!=Some(version){return Err("No matching update".into())}
    let update=latest(a)?.filter(|u|u.version==version).ok_or("Update changed")?;
    let bytes=tauri::async_runtime::block_on(update.download(|_,_|{},||{})).map_err(|e|e.to_string())?;
    let state=a.state::<crate::State>();
    let guard=state.1.lock().unwrap();
    let session=state.0.lock().unwrap().clone();
    crate::session::save(a,&session)?;
    update.install(bytes).map_err(|e|e.to_string())?;
    drop(guard);
    crate::shell::dock::stop();
    crate::restart_main(a)
}
