use std::{fs, path::PathBuf, sync::mpsc, time::Duration};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Window, WindowEvent};
mod layout;
use layout::Rect;

fn file(w: &Window) -> Option<PathBuf> {
    Some(
        w.app_handle()
            .path()
            .app_local_data_dir()
            .ok()?
            .join(format!("window-{}.json", w.label())),
    )
}

fn rect(w: &Window) -> Option<Rect> {
    let pos = w.outer_position().ok()?;
    let size = w.outer_size().ok()?;
    Some(Rect(pos.x, pos.y, size.width as i32, size.height as i32))
}

fn transient(w: &Window) -> bool {
    #[cfg(windows)]
    { super::dock::transient(w.label()) }
    #[cfg(not(windows))]
    { w.label() == super::side_owner() && super::dock::active() }
}

// A settings change may resize a hidden window, which the event writer ignores.
pub(super) fn remember_reset(w:&Window){
    if let (Some(path),Some(Rect(x,y,width,height)),Ok(dpi))=(file(w),rect(w),w.scale_factor()){
        if x > -32000 && y > -32000 {
            let _=fs::write(path,serde_json::json!([x,y,width,height,dpi]).to_string());
        }
    }
}

pub(super) fn watch(w: &Window) {
    let Some(path) = file(w) else { return };
    let (tx, rx) = mpsc::channel::<(Rect, f64)>();
    // Only the writer touches disk while the user is dragging a window.
    std::thread::spawn(move || {
        while let Ok(mut item) = rx.recv() {
            while let Ok(next) = rx.recv_timeout(Duration::from_millis(120)) {
                item = next;
            }
            let (Rect(x, y, width, height), dpi) = item;
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let tmp = path.with_extension("tmp");
            if fs::write(
                &tmp,
                serde_json::json!([x, y, width, height, dpi]).to_string(),
            )
            .is_ok()
            {
                let _ = fs::rename(tmp, &path);
            }
        }
    });
    let win = w.clone();
    w.on_window_event(move |event| {
        if matches!(
            event,
            WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::Focused(true)
        ) && !transient(&win) && win.is_visible().unwrap_or(false)
            && !win.is_minimized().unwrap_or(true)
            && !win.is_maximized().unwrap_or(true)
            && !win.is_fullscreen().unwrap_or(true)
        {
            if let Some(r) = rect(&win) {
                if r.2 > 0 && r.3 > 0 && r.0 > -32000 && r.1 > -32000 {
                    let dpi = win.scale_factor().unwrap_or(1.0);
                    if !transient(&win) { let _ = tx.send((r, dpi)); }
                }
            }
        }
    });
}

fn apply(w: &Window, Rect(x, y, width, height): Rect) {
    let _ = w.set_position(PhysicalPosition::new(x, y));
    // Tauri sizes the client area, positions refer to the outside frame.
    if let (Ok(outer), Ok(inner)) = (w.outer_size(), w.inner_size()) {
        let cw = (width as u32).saturating_sub(outer.width.saturating_sub(inner.width));
        let ch = (height as u32).saturating_sub(outer.height.saturating_sub(inner.height));
        if cw > 0 && ch > 0 {
            let _ = w.set_size(PhysicalSize::new(cw, ch));
        }
    }
}

// Saved bounds determine the monitor and Restore size, not initial presentation.
fn first_main(label:&str,shown:&std::sync::atomic::AtomicBool)->bool {
    label=="main" && !shown.swap(true,std::sync::atomic::Ordering::SeqCst)
}

pub(crate) fn show(w:&Window)->tauri::Result<()>{
    use std::sync::atomic::{AtomicBool,Ordering};
    static SHOWN:AtomicBool=AtomicBool::new(false);
    let initial=first_main(w.label(),&SHOWN);
    if initial { let _=w.maximize(); }
    if let Err(e)=w.show(){
        if initial{SHOWN.store(false,Ordering::SeqCst);}
        return Err(e);
    }
    if initial && !w.is_maximized().unwrap_or(false) { let _=w.maximize(); }
    Ok(())
}

#[test]
fn first_main_only_once_per_process(){
    let shown=std::sync::atomic::AtomicBool::new(false);
    for other in ["reader","first","second"]{assert!(!first_main(other,&shown));}
    assert!(first_main("main",&shown));
    assert!(!first_main("main",&shown));
}

pub(super) fn place(app: &AppHandle, w: &Window) {
    if w.is_minimized().unwrap_or(false) || w.is_maximized().unwrap_or(false) {
        return;
    }
    let Some(initial) = rect(w) else { return };
    let saved = file(w)
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<(i32, i32, i32, i32, f64)>(&b).ok())
        .filter(|&(_, _, width, height, dpi)| width > 0 && height > 0 && dpi > 0.0);
    let other = match w.label() {
        "first" => app.get_window("second"),
        "second" => app.get_window("first"),
        _ => None,
    }
    .filter(|o| o.is_visible().unwrap_or(false) && !o.is_minimized().unwrap_or(false));
    let target = saved.and_then(|(x, y, width, height, _)| {
        w.monitor_from_point(x as f64 + width as f64 / 2., y as f64 + height as f64 / 2.)
            .ok()
            .flatten()
    });
    let disconnected = saved.is_some() && target.is_none();
    let Some(m) = target
        .or_else(|| other.as_ref()?.current_monitor().ok().flatten())
        .or_else(|| w.primary_monitor().ok().flatten())
    else {
        return;
    };
    let area = m.work_area();
    let bounds = Rect(
        area.position.x,
        area.position.y,
        area.size.width as i32,
        area.size.height as i32,
    );
    let desired = if let Some((x, y, width, height, dpi)) = saved {
        let scale = m.scale_factor() / dpi;
        Rect(
            x,
            y,
            (width as f64 * scale).round() as i32,
            (height as f64 * scale).round() as i32,
        )
    } else {
        let scale = m.scale_factor() / w.scale_factor().unwrap_or(1.);
        let (width,height)=if w.label()=="main" {
            ((initial.2 as f64 * scale) as i32,(initial.3 as f64 * scale) as i32)
        }else{
            let (cw,ch)=super::free_size(&crate::settings(app));
            let (dw,dh)=w.inner_size().map(|inner|
                ((initial.2-inner.width as i32).max(0),(initial.3-inner.height as i32).max(0))
            ).unwrap_or_default();
            ((cw as f64*m.scale_factor()+dw as f64*scale).round() as i32,
             (ch as f64*m.scale_factor()+dh as f64*scale).round() as i32)
        };
        let y = if w.label() == "main" {
            (bounds.3 - height) / 2
        } else {
            bounds.3 - height - 32
        };
        Rect(
            bounds.0 + (bounds.2 - width) / 2,
            bounds.1 + y,
            width,
            height,
        )
    }
    .fit(bounds);
    if saved.is_none() || disconnected {
        if let Some(other) = other {
            if let Some(r) = rect(&other) {
                if other.label()==super::side_owner() && super::dock::active() {
                    let free=if r.0==bounds.0 {
                        Rect(r.0+r.2,bounds.1,bounds.2-r.2,bounds.3)
                    } else {Rect(bounds.0,bounds.1,r.0-bounds.0,bounds.3)};
                    if free.2>0 {apply(w,desired.fit(free));return}
                }
                let (next, adjust) = desired.avoid(bounds, r);
                if let Some(adjust) = adjust {
                    if w.label()!=super::side_owner() || !matches!(crate::settings(app)["dock"].as_str(),Some("left"|"right")){apply(&other, adjust);}
                }
                apply(w, next);
                return;
            }
        }
    }
    apply(w, desired);
}
