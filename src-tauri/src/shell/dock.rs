//! Pair the selected Companion with one resizable foreground window. All coordinates here
//! are physical pixels except WINDOWPLACEMENT, which uses workspace coordinates.
use std::sync::{Mutex,atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}};
use tauri::Manager;
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Dwm::{DwmGetWindowAttribute,DWMWA_EXTENDED_FRAME_BOUNDS},
    Graphics::Gdi::{GetMonitorInfoW,MonitorFromWindow,MONITORINFO,MONITOR_DEFAULTTONEAREST},
    UI::WindowsAndMessaging::*,
};

static FLOAT:Mutex<Option<BoxPx>>=Mutex::new(None);
static PREPARING:AtomicBool=AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);
// Some frameworks overwrite rcNormalPosition with their own cached bounds on restore.
static MINIMIZED:Mutex<Vec<Pair>>=Mutex::new(Vec::new());
static PAIR: Mutex<Option<Pair>> = Mutex::new(None);
pub fn active() -> bool { ACTIVE.load(SeqCst) }
static READER: AtomicUsize = AtomicUsize::new(0);
static MAIN: AtomicUsize = AtomicUsize::new(0);
static ALLOW_MAIN: AtomicBool = AtomicBool::new(true);
static MAIN_PAIRED: AtomicBool = AtomicBool::new(false);
static MAIN_PENDING: AtomicBool = AtomicBool::new(false);
static CHANGING: AtomicUsize = AtomicUsize::new(0);
static GENERATION: AtomicUsize = AtomicUsize::new(0);

fn remember_main(app: &tauri::AppHandle) {
    READER.store(app.get_window("reader").and_then(|w|w.hwnd().ok()).map_or(0,|h|h.0 as usize),SeqCst);
    let handle = app.get_window("main").and_then(|w| w.hwnd().ok());
    MAIN.store(handle.map_or(0, |h| h.0 as usize), SeqCst);
}

pub fn allow_main(app: &tauri::AppHandle, enabled: bool) {
    ALLOW_MAIN.store(enabled, SeqCst);
    remember_main(app);
}

pub fn main_paired() -> bool { MAIN_PAIRED.load(SeqCst) }

// Window placement synchronously dispatches move/size callbacks. Never wait
// for the pairing mutex in those callbacks, including during rollback.
struct Changing;
impl Changing {
    fn begin() -> Self {
        CHANGING.fetch_add(1, SeqCst);
        Self
    }
}
impl Drop for Changing {
    fn drop(&mut self) { CHANGING.fetch_sub(1, SeqCst); }
}

pub(super) fn transient(label: &str) -> bool {
    match label {
        name if name==super::side_owner() => active() || PREPARING.load(SeqCst) || CHANGING.load(SeqCst) != 0,
        "reader" => CHANGING.load(SeqCst)!=0 || PAIR.try_lock().map_or(true,|pair|pair.as_ref().is_some_and(|p|p.handle==READER.load(SeqCst))),
        "main" => main_paired() || MAIN_PENDING.load(SeqCst) || CHANGING.load(SeqCst) != 0,
        _ => false,
    }
}

#[derive(Clone,Copy,Debug,PartialEq)]
struct BoxPx(i32,i32,i32,i32);
impl From<RECT> for BoxPx {
    fn from(r:RECT)->Self {Self(r.left,r.top,r.right,r.bottom)}
}
fn split(area:BoxPx, left:bool, width:i32, min:i32)->Option<(BoxPx,BoxPx)> {
    let BoxPx(x,y,r,b)=area;
    let width=width.max(min).min((r-x)*45/100);
    if width<min || b-y<min {return None}
    Some(if left {
        (BoxPx(x,y,x+width,b),BoxPx(x+width,y,r,b))
    } else {
        (BoxPx(r-width,y,r,b),BoxPx(x,y,r-width,b))
    })
}
#[derive(Clone,Copy)]
struct Pair {
    handle:usize, pid:u32, before:WINDOWPLACEMENT, placed:BoxPx, edge:Option<(bool,i32)>,
}
fn rect(h:HWND)->Option<BoxPx>{
    let mut r=RECT::default();
    (unsafe{GetWindowRect(h,&mut r)}!=0).then(||r.into())
}
fn visible_frame(h:HWND)->Option<BoxPx>{
    let mut bounds=RECT::default();
    let result=unsafe{DwmGetWindowAttribute(h,DWMWA_EXTENDED_FRAME_BOUNDS as u32,
        (&mut bounds as *mut RECT).cast(),std::mem::size_of::<RECT>() as u32)};
    (result>=0 && bounds.right>bounds.left).then(||bounds.into())
}
fn seam(outer:BoxPx,frame:BoxPx,bar:BoxPx,left:bool)->Option<BoxPx>{
    let gap=if left{frame.0-bar.2}else{bar.0-frame.2};
    // Ignore stale bounds during desktop animations and deliberate overlaps.
    if !(1..=48).contains(&gap){return None}
    let mut target=outer;
    if left{target.0-=gap}else{target.2+=gap}
    Some(target)
}
// DWM excludes invisible resize margins from the painted frame.
fn bottom_target(outer:BoxPx,frame:BoxPx,work:BoxPx)->BoxPx{
    let inset=outer.3-frame.3;
    if (1..=48).contains(&inset) && outer.3==work.3{
        BoxPx(outer.0,outer.1,outer.2,work.3+inset)
    }else{outer}
}
fn flush_bottom(h:HWND,bar:BoxPx,area:BoxPx)->bool{
    bar.3==area.3 || ((1..=48).contains(&(bar.3-area.3)) &&
        visible_frame(h).is_some_and(|frame|(frame.3-area.3).abs()<=1))
}
fn clamp_restored(outer:BoxPx,frame:BoxPx,work:BoxPx)->BoxPx{
    let dx=(frame.2-work.2).clamp(0,48).min((frame.0-work.0).max(0));
    let dy=(work.1-frame.1).clamp(0,48);
    BoxPx(outer.0-dx,outer.1+dy,outer.2-(frame.2-work.2).clamp(0,48),outer.3+dy)
}
fn pid(h:HWND)->u32{
    let mut p=0;
    unsafe {GetWindowThreadProcessId(h,&mut p);}
    p
}
fn info(h:HWND)->Option<MONITORINFO>{
    let mut m=MONITORINFO::default();
    m.cbSize=std::mem::size_of::<MONITORINFO>() as u32;
    unsafe{(GetMonitorInfoW(MonitorFromWindow(h,MONITOR_DEFAULTTONEAREST),&mut m)!=0).then_some(m)}
}
fn resizable(style:u32,ex:u32,zoomed:bool)->bool{
    // Chromium and Electron can draw their own title bar without WS_CAPTION.
    ex & (WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE)==0 && style & WS_CHILD==0 &&
        (style & WS_THICKFRAME!=0 || (zoomed && style & WS_MAXIMIZEBOX!=0))
}
fn allowed_owner(handle: usize, owner: u32, main: usize, enabled: bool) -> bool {
    handle != 0 && owner != 0 &&
        (owner != std::process::id() || handle==READER.load(SeqCst) || (enabled && handle == main))
}
fn eligible(h:HWND)->bool {
    unsafe {
        if h.is_null() || !allowed_owner(h as usize,pid(h),MAIN.load(SeqCst),ALLOW_MAIN.load(SeqCst))
            || IsWindowVisible(h)==0 ||
            IsIconic(h)!=0 || IsHungAppWindow(h)!=0 || !GetWindow(h,GW_OWNER).is_null() {return false}
        let style=GetWindowLongW(h,GWL_STYLE) as u32;
        let ex=GetWindowLongW(h,GWL_EXSTYLE) as u32;
        if !resizable(style,ex,IsZoomed(h)!=0){return false}
        let Some(m)=info(h) else {return false};
        IsZoomed(h)!=0 || rect(h)!=Some(m.rcMonitor.into())
    }
}
// Preserve the DWM frame correction and the untouched outside edge.
fn shift_edge(mut peer:BoxPx,left:bool,delta:i32)->BoxPx{
    if left{peer.0+=delta}else{peer.2+=delta}
    peer
}
#[test]
fn live_width_preserves_frame_offsets(){
    let original=BoxPx(-7,0,842,1087);
    for left in [true,false]{
        let wider=shift_edge(original,left,if left{90}else{-90});
        assert_eq!(wider,if left{BoxPx(83,0,842,1087)}else{BoxPx(-7,0,752,1087)});
        assert_eq!(shift_edge(wider,left,if left{-90}else{90}),original);
    }
}
impl Pair {
    fn is_main(&self) -> bool {
        self.pid == std::process::id() && self.handle == MAIN.load(SeqCst)
    }
    fn attach(h:HWND, target:BoxPx)->Option<Self>{
        if !eligible(h){return None}
        let mut before=WINDOWPLACEMENT::default();
        before.length=std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        if unsafe{GetWindowPlacement(h,&mut before)}==0{return None}
        let m=info(h)?;
        let dx=m.rcWork.left-m.rcMonitor.left;
        let dy=m.rcWork.top-m.rcMonitor.top;
        let BoxPx(x,y,r,b)=target;
        let mut next=before;
        next.flags=0;
        next.showCmd=SW_SHOWNOACTIVATE as u32;
        next.rcNormalPosition=RECT{left:x-dx,top:y-dy,right:r-dx,bottom:b-dy};
        let owner=pid(h);
        if unsafe{SetWindowPlacement(h,&next)}==0{return None}
        // A maximized custom frame may keep its maximized state or restore
        // cached bounds after WM_SIZE. Finish restoring before sizing it.
        if pid(h)!=owner{return None}
        if unsafe{IsZoomed(h)}!=0 {unsafe{ShowWindow(h,SW_RESTORE);}}
        for attempt in 0..3 {
            if pid(h)!=owner || unsafe{IsIconic(h)}!=0 {break}
            if rect(h)!=Some(target) {
                unsafe{SetWindowPos(h,std::ptr::null_mut(),x,y,r-x,b-y,SWP_NOACTIVATE|SWP_NOZORDER);}
            }
            if attempt==2 {break}
            std::thread::sleep(std::time::Duration::from_millis(32));
            if rect(h)==Some(target){break}
        }
        if pid(h)!=owner{return None}
        let placed=rect(h)?;
        let pair=Self{handle:h as usize,pid:owner,before,placed,edge:None};
        if unsafe{IsZoomed(h)}!=0 || (placed.0-x).abs()>16 || (placed.2-r).abs()>16 {
            pair.restore();
            return None
        }
        Some(pair)
    }
    fn follow_width(&mut self,bar:HWND,generation:usize){
        let Some((left,previous))=self.edge else{return};
        let (Some(panel),Some(m))=(rect(bar),info(bar)) else{return};
        let area=BoxPx::from(m.rcWork);
        if (left && panel.0!=area.0) || (!left && panel.2!=area.2){return}
        let current=if left{panel.2}else{panel.0};
        if current==previous{return}
        let max=(area.2-area.0)*45/100;
        let edge=if left{current.min(area.0+max)}else{current.max(area.2-max)};
        let peer=self.handle as HWND;
        if generation!=GENERATION.load(SeqCst) || pid(peer)!=self.pid || rect(peer)!=Some(self.placed)
           || unsafe{IsIconic(peer)!=0 || IsZoomed(peer)!=0 || IsHungAppWindow(peer)!=0}{return}
        let old=self.placed;
        let BoxPx(x,y,r,b)=shift_edge(old,left,edge-previous);
        let flags=SWP_NOACTIVATE|SWP_NOZORDER;
        if r>x && edge!=previous {
            unsafe{SetWindowPos(peer,std::ptr::null_mut(),x,y,r-x,b-y,flags);}
        }
        let Some(actual)=rect(peer) else{return};
        self.placed=actual;
        let accepted=previous+if left{actual.0-old.0}else{actual.2-old.2};
        self.edge=Some((left,accepted));
        // Respect the peer's minimum size. Do not overwrite another drag event.
        if accepted!=current && rect(bar)==Some(panel) && generation==GENERATION.load(SeqCst){
            let (x,r)=if left{(panel.0,accepted)}else{(accepted,panel.2)};
            unsafe{SetWindowPos(bar,std::ptr::null_mut(),x,panel.1,r-x,panel.3-panel.1,flags);}
        }
    }
    fn align(&mut self,bar:HWND,left:bool){
        self.edge=rect(bar).map(|p|(left,if left{p.2}else{p.0}));
        let peer=self.handle as HWND;
        if pid(peer)!=self.pid || rect(peer)!=Some(self.placed){return}
        let (Some(frame),Some(panel))=(visible_frame(peer),visible_frame(bar)) else{return};
        let Some(m)=info(bar) else{return};
        let area=BoxPx::from(m.rcWork);
        if let Some(outer)=rect(bar){
            let next=bottom_target(outer,panel,area);
            if next!=outer{
                unsafe{SetWindowPos(bar,std::ptr::null_mut(),next.0,next.1,next.2-next.0,next.3-next.1,SWP_NOACTIVATE|SWP_NOZORDER);}
            }
        }
        let target=bottom_target(self.placed,frame,area);
        let BoxPx(x,y,r,b)=seam(target,frame,panel,left).unwrap_or(target);
        if BoxPx(x,y,r,b)==self.placed{return}
        if unsafe{SetWindowPos(peer,std::ptr::null_mut(),x,y,r-x,b-y,SWP_NOACTIVATE|SWP_NOZORDER)}!=0 {
            if let Some(actual)=rect(peer){self.placed=actual}
        }
    }
    fn restore(self){
        let h=self.handle as HWND;
        if pid(h)!=self.pid || unsafe{IsHungAppWindow(h)}!=0{return}
        let mut p=self.before;
        if unsafe{IsIconic(h)}!=0 {
            if p.showCmd==SW_SHOWMAXIMIZED as u32 {p.flags|=WPF_RESTORETOMAXIMIZED;}
            p.showCmd=SW_SHOWMINNOACTIVE as u32;
            let mut list=MINIMIZED.lock().unwrap();
            list.retain(|p|p.handle!=self.handle);
            list.push(self);
            if self.is_main() { MAIN_PENDING.store(true, SeqCst); }
        } else {
            // Respect a subsequent move, resize or maximize by the user.
            if rect(h)!=Some(self.placed) || unsafe{IsWindowVisible(h)}==0{return}
            if p.showCmd!=SW_SHOWMAXIMIZED as u32 {p.showCmd=SW_SHOWNOACTIVATE as u32;}
        }
        if unsafe{SetWindowPlacement(h,&p)}==0{return}
        if p.showCmd==SW_SHOWNOACTIVATE as u32 && pid(h)==self.pid && unsafe{IsZoomed(h)}==0{
            if let (Some(outer),Some(frame),Some(m))=(rect(h),visible_frame(h),info(h)){
                let work=BoxPx::from(m.rcWork);
                if (frame.2-work.2)<=48 && (work.1-frame.1)<=48 && (outer.2-frame.2).abs()<=48{
                    let BoxPx(x,y,r,b)=clamp_restored(outer,frame,work);
                    if BoxPx(x,y,r,b)!=outer{
                        unsafe{SetWindowPos(h,std::ptr::null_mut(),x,y,r-x,b-y,SWP_NOACTIVATE|SWP_NOZORDER);}
                    }
                }
            }
        }
    }
}

// Publish only if a concurrent hide/undock hasn't cancelled this placement.
fn publish(pair: Pair, generation: usize) -> bool {
    {
        let mut slot = PAIR.lock().unwrap();
        if generation == GENERATION.load(SeqCst) && slot.is_none()
            && (!pair.is_main() || ALLOW_MAIN.load(SeqCst))
        {
            MAIN_PAIRED.store(pair.is_main(), SeqCst);
            *slot = Some(pair);
            ACTIVE.store(true, SeqCst);
            return true;
        }
    }
    pair.restore();
    false
}

pub fn stop(){
    let _changing = Changing::begin();
    let pair = {
        let mut slot = PAIR.lock().unwrap();
        GENERATION.fetch_add(1, SeqCst);
        ACTIVE.store(false, SeqCst);
        MAIN_PAIRED.store(false, SeqCst);
        slot.take()
    };
    if let Some(pair)=pair {pair.restore()}
}

pub fn undock(window:&tauri::Window){
    if window.label()!=super::side_owner() {return}
    let _changing = Changing::begin();
    stop();
    let original = FLOAT.lock().unwrap().take();
    if let (Ok(h),Some(BoxPx(x,y,r,b)))=(window.hwnd(),original){
        unsafe{SetWindowPos(h.0,std::ptr::null_mut(),x,y,r-x,b-y,SWP_NOACTIVATE|SWP_NOZORDER);}
    }
}

// Keep the watcher from interpreting the intentionally hidden preparation
// phase as a request to release the other window.
pub fn show(window:&tauri::Window,side:&str,width:i32,candidate:usize)->tauri::Result<bool>{
    PREPARING.store(true,SeqCst);
    let _changing = Changing::begin();
    let mut paired=prepare(window,side,width,candidate).is_some();
    if !paired{let _=super::reset_size(window);}
    let result=window.show();
    if result.is_err(){undock(window)}
    else if paired {
        if let Ok(h)=window.hwnd(){
            let generation = GENERATION.load(SeqCst);
            let peer = PAIR.lock().unwrap().take();
            if let Some(mut peer) = peer {
                peer.align(h.0,side=="left");
                if !publish(peer, generation) {
                    if generation == GENERATION.load(SeqCst) { undock(window); }
                    paired = false;
                }
            }
        }
    }
    PREPARING.store(false,SeqCst);
    result.map(|_|paired && active())
}
// A floating tool can own focus even though the workspace behind it is
// the intended peer. Only look through overlays on the same desktop/monitor.
fn workspace_peer(app:&tauri::AppHandle,fg:HWND)->Option<HWND>{
    if fg.is_null(){return None}
    let floating=|h|unsafe{GetWindowLongW(h,GWL_EXSTYLE) as u32 & WS_EX_TOPMOST!=0};
    let own_overlay=(fg as usize==READER.load(SeqCst) && floating(fg)) || ["first","second","commands","files"].iter().any(|label|
        app.get_window(label).and_then(|w|w.hwnd().ok()).is_some_and(|h|h.0==fg));
    if !own_overlay && (!floating(fg) || fg as usize==READER.load(SeqCst) || unsafe{IsZoomed(fg)}!=0){
        return eligible(fg).then_some(fg)
    }
    let area=BoxPx::from(info(fg)?.rcWork);
    let mut h=fg;
    for _ in 0..256{
        h=unsafe{GetWindow(h,GW_HWNDNEXT)};
        if h.is_null(){break}
        if floating(h) || !eligible(h) || info(h).map(|m|BoxPx::from(m.rcWork))!=Some(area){continue}
        let mut cloaked=0u32;
        if unsafe{DwmGetWindowAttribute(h,windows_sys::Win32::Graphics::Dwm::DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),4)}==0 && cloaked==0{return Some(h)}
    }
    if !own_overlay && eligible(fg){Some(fg)}else{None}
}
fn prepare(window:&tauri::Window,side:&str,width:i32,candidate:usize)->Option<()>{
    remember_main(window.app_handle());
    if active(){return Some(())}
    let generation = GENERATION.load(SeqCst);
    let handle=window.hwnd().ok()?.0;
    let fg=workspace_peer(window.app_handle(),candidate as HWND)?;
    let original=rect(handle)?;
    let m=info(fg)?;
    let scale=window.monitor_from_point(m.rcWork.left as f64+1.,m.rcWork.top as f64+1.)
        .ok().flatten().map(|m|m.scale_factor()).unwrap_or(1.);
    let min=(360.*scale).ceil() as i32;
    let area=BoxPx::from(m.rcWork);
    let (mut bar,other)=split(area,side=="left",(width.clamp(360,720) as f64*scale).round() as i32,min)?;
    let pair=Pair::attach(fg,other).or_else(||{
        // A large minimum width on the peer can leave less room than requested.
        if bar.2-bar.0<=min{return None}
        let (compact,target)=split(area,side=="left",min,min)?;
        bar=compact;
        Pair::attach(fg,target)
    })?;
    let BoxPx(x,y,r,b)=bar;
    *FLOAT.lock().unwrap()=Some(original);
    if !publish(pair, generation) {
        FLOAT.lock().unwrap().take();
        return None;
    }
    for _ in 0..2 {
        if generation != GENERATION.load(SeqCst) { return None; }
        if unsafe{SetWindowPos(handle,std::ptr::null_mut(),x,y,r-x,b-y,SWP_NOACTIVATE|SWP_NOZORDER)}==0{break}
        if rect(handle)==Some(bar){return Some(())}
    }
    undock(window);
    None
}

pub fn watch(window:&tauri::Window){
    let Ok(handle)=window.hwnd() else{return};
    let first=handle.0 as usize;
    let Some(twice)=window.app_handle().get_window("second") else{return};
    let Ok(second)=twice.hwnd() else{return};
    let second=second.0 as usize;
    remember_main(window.app_handle());
    let window = window.clone();
    std::thread::spawn(move || {
        let watcher=std::thread::current();
        let other_watcher=watcher.clone();
        twice.on_window_event(move|event|{
            if active() && matches!(event,tauri::WindowEvent::Resized(_)){other_watcher.unpark()}
        });
        window.on_window_event(move|event|{
            if active() && matches!(event,tauri::WindowEvent::Resized(_)){watcher.unpark()}
        });
        let mut last=0;
        let mut notified = false;
        while unsafe{IsWindow(first as HWND)}!=0 {
            if !PREPARING.load(SeqCst) {
                let paired = main_paired();
                if paired != notified {
                    notified = paired;
                    crate::reader::automatic(window.app_handle(), paired);
                }
            }
            let delay=if active() || notified || !MINIMIZED.lock().unwrap().is_empty(){180}else{400};
            std::thread::park_timeout(std::time::Duration::from_millis(delay));
            let mut resumed=Vec::new();
            let mut minimized = MINIMIZED.lock().unwrap();
            minimized.retain(|p|{
                let target=p.handle as HWND;
                if pid(target)!=p.pid {return false}
                if unsafe{IsIconic(target)}!=0{return true}
                resumed.push(*p);
                false
            });
            let resuming = MAIN_PENDING.load(SeqCst).then(Changing::begin);
            MAIN_PENDING.store(minimized.iter().any(Pair::is_main), SeqCst);
            drop(minimized);
            for p in resumed {
                // Only intervene if the framework reapplied exactly our paired rectangle.
                if rect(p.handle as HWND)==Some(p.placed){p.restore()}
            }
            drop(resuming);
            if PREPARING.load(SeqCst){continue}
            if !active(){last=0;continue}
            let own=if super::side_owner()=="second"{second}else{first};
            let h=own as HWND;
            if unsafe{IsWindowVisible(h)==0 || IsIconic(h)!=0 || IsZoomed(h)!=0}{stop();continue}
            // A manual drag away from the screen edge releases the paired app.
            if let (Some(m),Some(bar))=(info(h),rect(h)){
                let area=BoxPx::from(m.rcWork);
                if bar.1!=area.1 || !flush_bottom(h,bar,area) || (bar.0!=area.0 && bar.2!=area.2){
                    FLOAT.lock().unwrap().take();
                    stop();
                    continue
                }
            }
            let generation = GENERATION.load(SeqCst);
            if !active(){continue}
            let current = *PAIR.lock().unwrap();
            if let Some(p)=current {
                let old=p.handle as HWND;
                if pid(old)!=p.pid || unsafe{IsIconic(old)!=0 || IsWindowVisible(old)==0}{
                    let _changing = Changing::begin();
                    if let Some(peer) = detach(generation) { peer.restore(); }
                    last=0;
                }else if rect(old)!=Some(p.placed){
                    let _ = detach(generation);
                    last=old as usize;
                    continue
                }else if p.edge.is_some_and(|(left,x)|rect(h).is_some_and(|bar|x!=if left{bar.2}else{bar.0})){
                    let _changing=Changing::begin();
                    // Never hold the slot mutex across synchronous window messages.
                    let peer={let mut slot=PAIR.lock().unwrap();
                        if generation==GENERATION.load(SeqCst){slot.take()}else{None}};
                    if let Some(mut peer)=peer{
                        peer.follow_width(h,generation);
                        publish(peer,generation);
                    }
                    continue
                }
            }
            let fg=unsafe{GetForegroundWindow()};
            if fg as usize==last || unsafe{IsZoomed(fg)}==0 || !eligible(fg) || (fg as usize==READER.load(SeqCst) && unsafe{GetWindowLongW(fg,GWL_EXSTYLE)} as u32 & WS_EX_TOPMOST!=0) {continue}
            let (Some(a),Some(b),Some(bar))=(info(h),info(fg),rect(h)) else{continue};
            let area=BoxPx::from(a.rcWork);
            if area!=BoxPx::from(b.rcWork) || bar.1!=area.1 || !flush_bottom(h,bar,area) {continue}
            let target=if bar.0==area.0 {BoxPx(bar.2,area.1,area.2,area.3)}
                else if bar.2==area.2 {BoxPx(area.0,area.1,bar.0,area.3)}else{continue};
            last=fg as usize;
            let _changing = Changing::begin();
            if let Some(old)=detach(generation){
                old.restore();
                // Restoring a maximized peer can take focus. Keep the chosen app in front.
                if unsafe{GetForegroundWindow()}==old.handle as HWND {
                    unsafe{SetForegroundWindow(fg);}
                }
            }
            if generation != GENERATION.load(SeqCst) || PREPARING.load(SeqCst) {continue}
            if let Some(mut peer) = Pair::attach(fg,target) {
                peer.align(h,bar.0==area.0);
                publish(peer, generation);
            }
        }
        stop();
        if notified { crate::reader::automatic(window.app_handle(), false); }
    });
}

fn detach(generation: usize) -> Option<Pair> {
    let mut slot = PAIR.lock().unwrap();
    if generation != GENERATION.load(SeqCst) { return None; }
    MAIN_PAIRED.store(false, SeqCst);
    slot.take()
}

#[test]
fn only_the_configured_main_handle_can_pair_in_process() {
    let own = std::process::id();
    assert!(allowed_owner(42, own, 42, true));
    assert!(!allowed_owner(42, own, 42, false));
    assert!(!allowed_owner(43, own, 42, true));
    assert!(!allowed_owner(42, own, 0, true));
    assert!(!allowed_owner(0, own, 0, true));
    assert!(allowed_owner(43, own + 1, 42, false));
}

#[test]
fn align_bottom_and_keep_restored_caption_inside_work_area(){
    let work=BoxPx(-1600,0,0,1000);
    for outer in [BoxPx(-1600,0,-400,1000),BoxPx(-400,0,0,1000)]{
        let mut frame=outer;
        frame.3-=7;
        let corrected=bottom_target(outer,frame,work);
        assert_eq!(corrected.3,1007);
        assert_eq!(bottom_target(corrected,frame,work),corrected);
    }
    assert_eq!(clamp_restored(BoxPx(-1200,0,13,970),BoxPx(-1193,0,6,963),work),BoxPx(-1206,0,7,970));
}

#[test]
fn align_only_the_shared_visible_edge(){
    let outer=BoxPx(0,0,900,900);
    let frame=BoxPx(7,0,893,893);
    assert_eq!(seam(outer,frame,BoxPx(901,0,1300,900),false),Some(BoxPx(0,0,908,900)));
    assert_eq!(seam(outer,frame,BoxPx(-400,0,0,900),true),Some(BoxPx(-7,0,900,900)));
    assert_eq!(seam(outer,frame,BoxPx(893,0,1200,900),false),None);
    assert_eq!(seam(outer,frame,BoxPx(1100,0,1500,900),false),None);
}
#[test]
fn custom_frames_can_pair_without_a_caption(){
    assert!(resizable(WS_THICKFRAME|WS_MAXIMIZEBOX,0,true));
    assert!(resizable(WS_THICKFRAME,0,false));
    assert!(!resizable(WS_THICKFRAME,WS_EX_TOOLWINDOW,true));
    assert!(!resizable(WS_THICKFRAME|WS_CHILD,0,true));
    assert!(!resizable(WS_CAPTION,0,false));
}
#[test]
fn respects_work_area_and_minimum_width(){
    let area=BoxPx(-1920,40,0,1080);
    assert_eq!(split(area,true,440,360),Some((BoxPx(-1920,40,-1480,1080),BoxPx(-1480,40,0,1080))));
    assert_eq!(split(area,false,440,360).unwrap().0,BoxPx(-440,40,0,1080));
    assert!(split(BoxPx(0,0,760,800),false,440,360).is_none());
}
