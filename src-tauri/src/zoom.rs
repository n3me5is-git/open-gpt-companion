use serde_json::Value;
use tauri::Webview;

const LEVELS:[u64;13]=[50,67,75,80,90,100,110,125,150,175,200,250,300];

fn default(prefs:&Value)->u64 {
    prefs["defaultZoom"].as_u64().filter(|n|LEVELS.contains(n)).unwrap_or(100)
}

#[cfg(not(windows))]
static LAST:std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String,u64>>>=
    std::sync::LazyLock::new(Default::default);

pub fn forget(id:&str) {
    #[cfg(not(windows))]
    LAST.lock().unwrap().remove(id);
    #[cfg(windows)]
    let _=id;
}

fn current(view:&Webview)->Result<u64,String>{
    #[cfg(windows)]
    {
        let (tx,rx)=std::sync::mpsc::channel();
        view.with_webview(move |web|unsafe{
            let mut factor=1.0_f64;
            let ok=web.controller().ZoomFactor(&mut factor).is_ok();
            if ok {let _=tx.send((factor*100.).round() as u64);}
        }).map_err(|e|e.to_string())?;
        rx.recv_timeout(std::time::Duration::from_secs(2)).map_err(|_|"Zoom unavailable".into())
    }
    #[cfg(not(windows))]
    Ok(*LAST.lock().unwrap().get(view.label()).unwrap_or(&100))
}

fn apply(view:&Webview,n:u64)->Result<(),String>{
    view.set_zoom(n as f64/100.).map_err(|e|e.to_string())?;
    #[cfg(not(windows))]
    LAST.lock().unwrap().insert(view.label().to_owned(),n);
    Ok(())
}

pub fn init(view:&Webview,prefs:&Value)->Result<(),String>{
    apply(view,default(prefs))
}

fn step(n:u64,up:bool)->u64{
    if up {LEVELS.into_iter().find(|x|*x>n).unwrap_or(300)}
    else {LEVELS.into_iter().rev().find(|x|*x<n).unwrap_or(50)}
}

pub fn command(view:&Webview,op:&str,prefs:&Value)->crate::Outcome {
    let n=match op{
        "read"=>return current(view).map(Value::from),
        "reset"=>default(prefs),
        "in"|"out"=>step(current(view)?,op=="in"),
        _=>return Err("Invalid zoom action".into())
    };
    apply(view,n)?;
    Ok(n.into())
}

#[test]
fn zoom_bounds_and_defaults(){
    assert_eq!(default(&Value::Null),100);
    assert_eq!(default(&serde_json::json!({"defaultZoom":0})),100);
    assert_eq!(default(&serde_json::json!({"defaultZoom":125})),125);
    assert_eq!(step(300,true),300);
    assert_eq!(step(50,false),50);
    assert_eq!(step(112,true),125);
    assert_eq!(step(112,false),110);
}
