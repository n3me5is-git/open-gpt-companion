//! GitHub is the release trust root. No webview supplies a URL, digest, path or arguments.
use crate::{diagnostics,storage};
use reqwest::blocking::Client;
use semver::Version;
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::{fs,io::{Cursor,Read,Write},path::Path,sync::{LazyLock,Mutex},time::Duration};
use tauri::{AppHandle,Emitter,Manager};

const REPO:&str="n3me5is-git/open-gpt-companion";
const MAX:u64=96*1024*1024;
static AVAILABLE:Mutex<Option<String>>=Mutex::new(None);
static LOCK:Mutex<()>=Mutex::new(());
static CURRENT:LazyLock<Version>=LazyLock::new(||Version::parse(env!("CARGO_PKG_VERSION")).unwrap());
type Result<T>=std::result::Result<T,String>;
const BAD:&str="Invalid GitHub release";
const NETWORK:&str="GitHub request failed";
const FILE:&str="Could not stage update";

pub fn supported()->bool{true}
pub fn available()->Option<String>{AVAILABLE.lock().unwrap().clone()}
struct Asset{ version:String, url:String, digest:String, size:u64 }

fn release(data:&Value,mode:&str)->Result<Option<Asset>>{
    if data["prerelease"]!=false || data["draft"]!=false {return Err(BAD.into())}
    let tag=data["tag_name"].as_str().ok_or(BAD)?;
    let v=Version::parse(tag.strip_prefix('v').ok_or(BAD)?).map_err(|_|BAD)?;
    if !v.pre.is_empty() || !v.build.is_empty() {return Err(BAD.into())}
    if v<=*CURRENT{return Ok(None)}
    let suffix=match mode{"portable"=>"portable.zip","all-users"|"personal"=>"setup.exe",_=>return Err(BAD.into())};
    let name=format!("Open-GPT-Companion-{tag}-x64-{suffix}");
    let url=format!("https://github.com/{REPO}/releases/download/{tag}/{name}");
    let a=data["assets"].as_array().ok_or(BAD)?.iter().find(|a|a["name"]==name).ok_or(BAD)?;
    let digest=a["digest"].as_str().and_then(|d|d.strip_prefix("sha256:")).ok_or(BAD)?;
    let size=a["size"].as_u64().ok_or(BAD)?;
    if a["browser_download_url"]!=url || a["state"]!="uploaded" || !(64..=MAX).contains(&size)
        || digest.len()!=64 || !digest.bytes().all(|c|c.is_ascii_hexdigit()){return Err(BAD.into())}
    Ok(Some(Asset{version:v.to_string(),url,digest:digest.to_ascii_lowercase(),size}))
}

fn client()->Result<Client>{
    Client::builder().user_agent(concat!("Open-GPT-Companion/",env!("CARGO_PKG_VERSION")))
        .https_only(true).timeout(Duration::from_secs(90)).connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::custom(|a|{
            if a.previous().len()<5 && a.url().scheme()=="https" && matches!(a.url().host_str(),
                Some("github.com"|"release-assets.githubusercontent.com"|"objects.githubusercontent.com")){
                a.follow()
            }else{a.stop()}
        })).build().map_err(|_|NETWORK.into())
}
fn latest(client:&Client)->Result<Option<Asset>>{
    let response=client.get(format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .timeout(Duration::from_secs(15)).send().map_err(|_|NETWORK)?;
    if response.status().as_u16()==404{return Ok(None)}
    if response.status().as_u16()!=200{return Err(NETWORK.into())}
    let data:Value=serde_json::from_reader(response.take(1024*1024)).map_err(|_|BAD)?;
    release(&data,storage::mode())
}
pub fn check(app:&AppHandle)->Result<()> {
    if *diagnostics::DEMO{return Err("Offline demo".into())}
    let _guard=LOCK.try_lock().map_err(|_|"Update busy")?;
    let found=latest(&client()?)?;
    *AVAILABLE.lock().unwrap()=found.map(|a|a.version);
    let _=app.emit("refresh",());
    Ok(())
}
fn digest(bytes:&[u8])->String {
    Sha256::digest(bytes).iter().map(|b|format!("{b:02x}")).collect()
}
fn verified(a:&Asset,bytes:&[u8])->bool{
    a.size==bytes.len() as u64 && digest(bytes)==a.digest
}
fn unpack(bytes:Vec<u8>)->Result<Vec<u8>>{
    let mut zip=zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_|BAD)?;
    let entry=zip.by_name(storage::PORTABLE).map_err(|_|BAD)?;
    let size=entry.size();
    if !(64..=MAX).contains(&size) || entry.compression()!=zip::CompressionMethod::Stored {return Err(BAD.into())}
    let mut exe=Vec::new();
    entry.take(size+1).read_to_end(&mut exe).map_err(|_|BAD)?;
    if exe.len() as u64!=size || !exe.starts_with(b"MZ"){return Err(BAD.into())}
    Ok(exe)
}
fn write_new(path:&Path,bytes:&[u8])->Result<()> {
    let mut f=fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|_|FILE)?;
    f.write_all(bytes).and_then(|_|f.sync_all()).map_err(|_|FILE.into())
}
fn replace_portable(bytes:Vec<u8>)->Result<()> {
    let exe=std::env::current_exe().map_err(|_|FILE)?;
    let next=exe.with_extension(format!("{}.new",uuid::Uuid::new_v4()));
    let old=exe.with_extension("exe.previous");
    write_new(&next,&unpack(bytes)?)?;
    // ReplaceFileW atomically swaps the program and retains a backup.
    use std::os::windows::ffi::OsStrExt;
    let wide=|p:&Path|p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let ok=unsafe{windows_sys::Win32::Storage::FileSystem::ReplaceFileW(wide(&exe).as_ptr(),
        wide(&next).as_ptr(),wide(&old).as_ptr(),0,std::ptr::null(),std::ptr::null())};
    if ok==0 {let _=fs::remove_file(next);return Err(FILE.into())}
    Ok(())
}
fn launch(app:&AppHandle,a:&Asset,bytes:&[u8])->Result<()>{
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    if !bytes.starts_with(b"MZ"){return Err(BAD.into())}
    let dir=app.path().app_local_data_dir().map_err(|_|FILE)?.join("Updates").join(uuid::Uuid::new_v4().to_string());
    fs::create_dir_all(&dir).map_err(|_|FILE)?;
    let installer=dir.join("setup.exe");
    write_new(&installer,bytes)?;
    use std::os::windows::fs::OpenOptionsExt;
    let mut locked=fs::OpenOptions::new().read(true).share_mode(1).open(&installer).map_err(|_|FILE)?;
    let mut copy=Vec::new();
    locked.read_to_end(&mut copy).map_err(|_|FILE)?;
    if !verified(a,&copy){return Err(BAD.into())}
    let name=installer.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    // Elevate before exiting so cancelling UAC leaves the running app intact.
    let (verb,args)=match storage::mode(){
        "personal"=>(windows_sys::w!("open"),windows_sys::w!("/CurrentUser /P /UPDATE /R /NS /ARGS --ogc-main")),
        "all-users"=>(windows_sys::w!("runas"),windows_sys::w!("/AllUsers /P /UPDATE /R /NS /ARGS --ogc-main")),
        _=>return Err(BAD.into()),
    };
    let rc=unsafe{ShellExecuteW(std::ptr::null_mut(),verb,name.as_ptr(),args,std::ptr::null(),1)};
    if rc as isize<=32{return Err("Installer cancelled or blocked".into())}
    Ok(())
}
pub fn install(app:&AppHandle,requested:&str)->Result<()>{
    if *diagnostics::DEMO || available().as_deref()!=Some(requested){return Err(BAD.into())}
    let _guard=LOCK.try_lock().map_err(|_|"Update busy")?;
    let client=client()?;
    let asset=latest(&client)?.filter(|a|a.version==requested).ok_or(BAD)?;
    let response=client.get(&asset.url).send().map_err(|_|NETWORK)?;
    if response.status().as_u16()!=200{return Err(NETWORK.into())}
    let mut bytes=Vec::new();
    response.take(asset.size+1).read_to_end(&mut bytes).map_err(|_|NETWORK)?;
    if !verified(&asset,&bytes){return Err(BAD.into())}
    let state=app.state::<crate::State>();
    let guard=state.1.lock().unwrap();
    let session=state.0.lock().unwrap().clone();
    crate::session::save(app,&session)?;
    let portable=storage::portable_dir().is_some();
    if portable {replace_portable(bytes)?} else {launch(app,&asset,&bytes)?}
    crate::shell::dock::stop();
    drop(guard);
    if portable {crate::restart_main(app)}
    app.exit(0);
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    use serde_json::json;
    #[test]
    fn restrict_release_and_package(){
        assert_eq!(digest(b"abc"),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let bytes=[42u8;123];
        let name="Open-GPT-Companion-v99.0.0-x64-setup.exe";
        let mut r=json!({"tag_name":"v99.0.0","prerelease":false,"draft":false,"assets":[{
            "name":name,"size":123,"state":"uploaded","digest":format!("sha256:{}",digest(&bytes)),
            "browser_download_url":format!("https://github.com/{REPO}/releases/download/v99.0.0/{name}")
        }]});
        let a=release(&r,"personal").unwrap().unwrap();
        assert!(verified(&a,&bytes));
        assert!(!verified(&a,&[41u8;123]));
        assert_eq!(release(&r,"all-users").unwrap().unwrap().url,a.url);
        assert!(release(&r,"unknown").is_err());
        assert!(release(&r,"portable").is_err());
        r["assets"][0]["browser_download_url"]=json!("https://unrelated.example/test.exe");
        assert!(release(&r,"personal").is_err());
        r["tag_name"]=json!("v0.0.1");
        assert!(release(&r,"personal").unwrap().is_none());
        r["prerelease"]=json!(true);
        assert!(release(&r,"personal").is_err());
    }
    #[test]
    fn portable_extracts_only_the_expected_binary(){
        let mut zip=zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file(storage::PORTABLE,zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored)).unwrap();
        let data=[b"MZ".as_slice(),&[2u8;125]].concat();
        zip.write_all(&data).unwrap();
        assert_eq!(unpack(zip.finish().unwrap().into_inner()).unwrap(),data);
        assert!(unpack(vec![0;50]).is_err());
    }
}
