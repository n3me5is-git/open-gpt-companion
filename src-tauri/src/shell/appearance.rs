use tauri::{AppHandle,Manager};
use winreg::{enums::HKEY_CURRENT_USER,RegKey};

fn light(name:&str)->bool{
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k|k.get_value::<u32,_>(name)).unwrap_or(1)!=0
}
pub fn explorer_light()->bool{light("AppsUseLightTheme")}

fn invert(pixels:&mut [u8]){
    for p in pixels.chunks_exact_mut(4){
        for channel in &mut p[..3]{*channel=255-*channel;}
    }
}

fn update(app:&AppHandle,black:bool){
    let Some(base)=app.default_window_icon() else{return};
    let mut rgba=base.rgba().to_vec();
    if black{invert(&mut rgba)}
    let icon=tauri::image::Image::new_owned(rgba,base.width(),base.height());
    if let Some(tray)=app.tray_by_id(super::TRAY){let _=tray.set_icon(Some(icon.clone()));}
    for label in ["main","first","second","reader"]{
        if let Some(w)=app.get_window(label){let _=w.set_icon(icon.clone());}
    }
}

pub fn watch(app:&AppHandle){
    let app=app.clone();
    std::thread::spawn(move||{
        let mut previous=None;
        loop{
            let system=light("SystemUsesLightTheme");
            let explorer=explorer_light();
            if previous!=Some((system,explorer)){
                update(&app,system);
                let state=app.state::<crate::State>();
                let _guard=state.1.lock().unwrap();
                let prefs=crate::settings(&app);
                let owner=RegKey::predef(HKEY_CURRENT_USER)
                    .open_subkey(r"Software\Classes\*\shell\OpenGPTCompanion")
                    .and_then(|k|k.get_value::<String,_>("Owner")).ok();
                if prefs["fileIntegration"]==true && owner.is_some_and(|p|std::env::current_exe().is_ok_and(|exe|exe==std::path::Path::new(&p))){
                    let _=crate::files::menu::configure(&app,&prefs);
                }
                previous=Some((system,explorer));
            }
            std::thread::sleep(std::time::Duration::from_secs(8));
        }
    });
}

#[test]
fn inversion_preserves_transparency(){
    let mut pixels=[255,255,255,230,0,0,0,0];
    invert(&mut pixels);
    assert_eq!(pixels,[0,0,0,230,255,255,255,0]);
}
