use std::{fs,io,path::{Path,PathBuf}};
use tauri::Manager;

const MARKER:&str="reset.pending";
const INTENT:&[u8]=b"Open GPT Companion: confirmed local reset v1";

pub fn request_reset(app:&tauri::AppHandle)->io::Result<()>{
    use io::Write;
    let dir=app.path().app_config_dir().map_err(io::Error::other)?;
    fs::create_dir_all(&dir)?;
    let mut file=fs::File::create_new(dir.join(MARKER))?;
    file.write_all(INTENT)?;
    file.sync_all()
}

// Run before restoring any profile. The marker contains no user-controlled paths.
// The portable Data folder can contain unrelated files. Never remove the root.
pub fn finish_reset(app:&tauri::AppHandle)->io::Result<()>{
    let config=app.path().app_config_dir().map_err(io::Error::other)?;
    let local=app.path().app_local_data_dir().map_err(io::Error::other)?;
    finish(&config,&local)
}

fn finish(config:&Path,local:&Path)->io::Result<()>{
    let marker=config.join(MARKER);
    if !marker.try_exists()? || fs::read(&marker)?!=INTENT {return Ok(())}
    for name in ["profiles","demo","Updates","diagnostics"] {
        let path=local.join(name);
        for attempt in 0..=40 {
            match fs::remove_dir_all(&path){
                Ok(())=>break,
                Err(e) if e.kind()==io::ErrorKind::NotFound=>break,
                Err(e) if attempt==40=>return Err(e),
                Err(_)=>std::thread::sleep(std::time::Duration::from_millis(100)),
            }
        }
    }
    for (root,names) in [
        (config,&["settings.json","settings.tmp","tabs.json","tabs.tmp","startup.once"][..]),
        (local,&["window-main.json","window-first.json","window-second.json"][..]),
    ]{
        for name in names {
            if let Err(e)=fs::remove_file(root.join(name)){
                if e.kind()!=io::ErrorKind::NotFound{return Err(e)}
            }
        }
    }
    fs::remove_file(marker)
}

#[test]
fn reset_is_confirmed_scoped_and_one_shot(){
    let root=std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let config=root.join("config");
    fs::create_dir_all(&config).unwrap();
    fs::create_dir_all(root.join("profiles/a")).unwrap();
    for file in ["profiles/a/Cookies","config/settings.json","config/tabs.json","window-first.json","keep.txt"]{
        fs::write(root.join(file),"fixture").unwrap();
    }
    finish(&config,&root).unwrap();
    assert!(root.join("profiles/a/Cookies").exists());
    fs::write(config.join(MARKER),INTENT).unwrap();
    finish(&config,&root).unwrap();
    for file in ["profiles","config/settings.json","config/tabs.json","window-first.json","config/reset.pending"]{
        assert!(!root.join(file).exists());
    }
    fs::write(config.join("settings.json"),"new").unwrap();
    finish(&config,&root).unwrap();
    assert!(config.join("settings.json").exists() && root.join("keep.txt").exists());
    fs::remove_dir_all(root).unwrap();
}

pub const PORTABLE:&str="Open-GPT-Companion-Portable.exe";
pub fn portable_dir()->Option<PathBuf>{
    let exe=std::env::current_exe().ok()?;
    if !exe.file_name()?.to_str()?.eq_ignore_ascii_case(PORTABLE){return None}
    Some(exe.parent()?.join("Data"))
}

pub fn mode()->&'static str {
    if portable_dir().is_some() {"portable"}
    else if std::env::current_exe().is_ok_and(|p|p.with_file_name("machine.install").is_file()) {"all-users"}
    else {"personal"}
}
