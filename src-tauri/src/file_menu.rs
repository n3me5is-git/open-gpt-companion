use serde_json::Value;
use tauri::{Manager,AppHandle};
use crate::i18n::{index,tr};

pub fn configure(a:&AppHandle,s:&Value)->Result<(),String>{
    if *crate::diagnostics::DEMO{return Ok(())}
    let enable=s["fileIntegration"]==true;
    let lang=index(s["language"].as_str().unwrap_or("en"));
    let mut tasks=vec![("main",tr(lang,"Main Window","Finestra principale")),("first","Companion Main")];
    if s["secondEnabled"]!=false{tasks.push(("second","Companion Twice"))}
    tasks.push(("send",tr(lang,"Send to Chat","Invia alla chat")));
    install(a,enable,tr(lang,"Ask Open GPT Companion","Chiedi a Open GPT Companion"),tasks).map_err(|e|e.to_string())
}
fn flag(id:&str)->String{
    if id=="send"{"--ogc-send".into()}else{format!("--ogc-ask-{id}")}
}
type ResultBox=Result<(),Box<dyn std::error::Error>>;
#[cfg(windows)]
fn install(a:&AppHandle,enable:bool,title:&str,tasks:Vec<(&str,&str)>)->ResultBox{
    use winreg::{RegKey,enums::HKEY_CURRENT_USER};
    use windows::{core::{HSTRING,Interface},Win32::{System::Com::{CoCreateInstance,CoInitializeEx,CoUninitialize,IPersistFile,CLSCTX_INPROC_SERVER,COINIT_APARTMENTTHREADED},UI::Shell::{IShellLinkW,ShellLink}}};
    let root=RegKey::predef(HKEY_CURRENT_USER);
    let key=r"Software\Classes\*\shell\OpenGPTCompanion";
    let path=std::env::current_exe()?.display().to_string();
    let link=a.path().data_dir()?.join(r"Microsoft\Windows\SendTo\Open GPT Companion.lnk");
    let existing=root.open_subkey(key).ok();
    let owner=existing.as_ref().and_then(|k|k.get_value::<String,_>("Owner").ok());
    if !enable{
        if owner.as_ref()==Some(&path){
            if link.exists(){std::fs::remove_file(link)?}
            root.delete_subkey_all(key)?;
        }
        return Ok(())
    }
    if (existing.is_some() || link.exists()) && owner.as_ref()!=Some(&path){return Err("File menu already registered by another installation".into())}
    let icon=if crate::shell::appearance::explorer_light(){
        let dir=a.path().app_local_data_dir()?.join("ShellIcons");
        std::fs::create_dir_all(&dir)?;
        let file=dir.join("companion-black.ico");
        let bytes=include_bytes!("../icons/black.ico");
        if std::fs::read(&file).ok().as_deref()!=Some(&bytes[..]){std::fs::write(&file,bytes)?;}
        file.display().to_string()
    }else{path.clone()};
    let icon_value=format!("\"{icon}\",0");
    let k=root.create_subkey(key)?.0;
    k.set_value("Owner",&path)?;
    k.set_value("MUIVerb",&title)?;
    k.set_value("Icon",&icon_value)?;
    k.set_value("SubCommands",&"")?;
    k.set_value("MultiSelectModel",&"Single")?;
    if k.open_subkey("shell").is_ok(){k.delete_subkey_all("shell")?}
    for (n,(id,label)) in tasks.iter().enumerate(){
        let item=k.create_subkey(format!(r"shell\{n}{id}"))?.0;
        item.set_value("MUIVerb",label)?;
        item.set_value("Icon",&icon_value)?;
        item.create_subkey("command")?.0.set_value("",&format!("\"{path}\" {} \"%1\"",flag(id)))?;
    }
    std::fs::create_dir_all(link.parent().unwrap())?;
    std::thread::spawn(move||unsafe{
        CoInitializeEx(None,COINIT_APARTMENTTHREADED).ok()?;
        let result=(||->windows::core::Result<()>{
            let l:IShellLinkW=CoCreateInstance(&ShellLink,None,CLSCTX_INPROC_SERVER)?;
            l.SetPath(&HSTRING::from(path.as_str()))?;
            l.SetArguments(&HSTRING::from("--ogc-send"))?;
            l.SetIconLocation(&HSTRING::from(icon.as_str()),0)?;
            l.cast::<IPersistFile>()?.Save(&HSTRING::from(link.as_os_str()),true)
        })();
        CoUninitialize();
        result
    }).join().map_err(|_|"Send To unavailable")??;
    Ok(())
}
#[cfg(unix)]
fn managed(path:std::path::PathBuf,body:Option<String>)->ResultBox{
    use std::os::unix::fs::PermissionsExt;
    if path.symlink_metadata().is_ok(){
        if path.is_symlink() || !std::fs::read_to_string(&path)?.contains("ogc-generated-menu"){
            if body.is_none(){return Ok(())}
            return Err("Existing file manager action".into())
        }
        std::fs::remove_file(&path)?;
    }
    if let Some(text)=body{
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(&path,text)?;
        std::fs::set_permissions(path,std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}
#[cfg(unix)]
fn install(a:&AppHandle,enable:bool,title:&str,tasks:Vec<(&str,&str)>)->ResultBox{
    #[cfg(target_os="linux")]
    let exe=std::env::current_exe()?;
    #[cfg(target_os="linux")]
    let exe=a.env().appimage.clone().map(std::path::PathBuf::from).unwrap_or(exe);
    #[cfg(target_os="macos")]
    let exe=std::env::current_exe()?;
    let path=exe.to_str().ok_or("Unsupported path")?;
    if path.contains(['\n','\r']){return Err("Unsupported path".into())}
    let quoted=path.replace('\'',"'\\''");
    #[cfg(target_os="linux")]
    {
        let dir=a.path().data_dir()?;
        let folder=dir.join("nautilus/scripts/Ask Open GPT Companion");
        let exec=path.replace('\\',"\\\\\\\\").replace('"',"\\\\\"").replace('$',"\\\\$").replace('`',"\\\\`").replace('%',"%%");
        let mut menu=format!("[Desktop Entry]\n# ogc-generated-menu\nType=Service\nMimeType=all/allfiles;\nX-KDE-Submenu={title}\nX-KDE-RequiredNumberOfUrls=1\nActions={};\n",tasks.iter().map(|t|t.0).collect::<Vec<_>>().join(";"));
        for (id,name) in [("main","Main Window"),("first","Companion Main"),("second","Companion Twice"),("send","Send to Chat")]{
            let task=tasks.iter().find(|t|t.0==id);
            let arg=flag(id);
            managed(folder.join(name),(enable && task.is_some()).then(||format!("#!/bin/sh\n# ogc-generated-menu\n[ \"$#\" = 1 ] || exit 1\ncase \"$1\" in /*) f=$1;; *) f=$PWD/$1;; esac\nexec '{quoted}' {arg} \"$f\"\n")))?;
            if let Some((_,label))=task{menu.push_str(&format!("\n[Desktop Action {id}]\nName={label}\nExec=\"{exec}\" {arg} %f\n"))}
        }
        managed(dir.join("kio/servicemenus/open-gpt-companion.desktop"),enable.then_some(menu))?;
        if !enable{let _=std::fs::remove_dir(folder);}
    }
    #[cfg(target_os="macos")]
    {
        let dir=a.path().home_dir()?.join("Library/Services");
        for (id,name) in [("main","Main Window"),("first","Companion Main"),("second","Companion Twice"),("send","Send to Chat")]{
            let folder=dir.join(format!("Open GPT Companion - {name}.workflow"));
            let on=enable && tasks.iter().any(|t|t.0==id);
            let cmd=format!("exec '{quoted}' {} \"$@\"",flag(id)).replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;");
            let doc=include_str!("finder.wflow").replace("@COMMAND@",&cmd);
            let info=include_str!("finder.plist").replace("@TITLE@",&format!("{title} - {name}")).replace("@ID@",id);
            managed(folder.join("Contents/document.wflow"),on.then_some(doc))?;
            managed(folder.join("Contents/Info.plist"),on.then_some(info))?;
            if !on{let _=std::fs::remove_dir(folder.join("Contents"));let _=std::fs::remove_dir(folder);}
        }
    }
    Ok(())
}
