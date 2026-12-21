use std::path::PathBuf;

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
