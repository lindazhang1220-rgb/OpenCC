use serde_json::{json,Value};
use std::{fs::OpenOptions,io::Write,os::unix::ffi::OsStrExt,path::PathBuf};
unsafe extern "C"{fn opencc_choose_srt(destination:*mut u8,capacity:usize,directory:*const std::ffi::c_char)->i32;}
unsafe extern "C"{fn opencc_choose_folder(destination:*mut u8,capacity:usize,title:*const std::ffi::c_char)->i32;}
unsafe extern "C"{fn opencc_choose_media(destination:*mut u8,capacity:usize,title:*const std::ffi::c_char)->i32;}
unsafe extern "C"{fn opencc_begin_native_media_focus()->i32;fn opencc_end_native_media_focus()->i32;}
pub fn native_media_focus(begin:bool)->Result<(),String>{
    let result=unsafe{if begin{opencc_begin_native_media_focus()}else{opencc_end_native_media_focus()}};
    if result<0{Err("Native media picker focus is unavailable".into())}else{Ok(())}
}
pub fn choose_media(title:String)->Result<Option<PathBuf>,String>{
    if title.is_empty()||title.len()>2048{return Err("Invalid media picker title".into());}
    let title=std::ffi::CString::new(title).map_err(|_|"Invalid media picker title")?;let mut bytes=vec![0u8;16*1024];
    match unsafe{opencc_choose_media(bytes.as_mut_ptr(),bytes.len(),title.as_ptr())}{
        0=>Ok(None),1=>{let end=bytes.iter().position(|&b|b==0).ok_or("Invalid media path")?;let path=PathBuf::from(std::ffi::OsStr::from_bytes(&bytes[..end]));
            if !path.is_absolute()||!path.is_file(){return Err("Selected input media is unavailable".into());}Ok(Some(path))},_=>Err("Media picker is unavailable".into())
    }
}
pub fn choose_folder(title: String) -> Result<Option<PathBuf>, String> {
    if title.is_empty() || title.len() > 2048 {
        return Err("Invalid folder picker title".into());
    }
    let title = std::ffi::CString::new(title).map_err(|_| "Invalid folder picker title")?;
    let mut bytes = vec![0u8; 16 * 1024];
    match unsafe { opencc_choose_folder(bytes.as_mut_ptr(), bytes.len(), title.as_ptr()) } {
        0 => Ok(None),
        1 => {
            let end = bytes.iter().position(|&value| value == 0).ok_or("Invalid folder path")?;
            Ok(Some(PathBuf::from(std::ffi::OsStr::from_bytes(&bytes[..end]))))
        }
        _ => Err("Folder picker is unavailable".into()),
    }
}
pub fn choose_path()->Result<Option<PathBuf>,String>{
    let directory=crate::folder_preferences::subtitle_directory()
        .and_then(|path|std::ffi::CString::new(path.as_os_str().as_bytes()).ok());
    let initial=directory.as_ref().map_or(std::ptr::null(), |path|path.as_ptr());
    let mut bytes=vec![0u8;16*1024];
    match unsafe{opencc_choose_srt(bytes.as_mut_ptr(),bytes.len(),initial)}{
        0=>Ok(None),1=>{let end=bytes.iter().position(|&b|b==0).ok_or("保存路径无效")?;let path=PathBuf::from(std::ffi::OsStr::from_bytes(&bytes[..end]));
            if !path.is_absolute()||path.extension().and_then(|v|v.to_str()).is_none_or(|v|!v.eq_ignore_ascii_case("srt")){return Err("请选择新的 .srt 文件".into());}Ok(Some(path))},_=>Err("保存窗口不可用".into())
    }
}
pub fn save_srt(transcript:Value,path:Option<PathBuf>)->Result<Value,String>{
    let Some(path)=path else{return Ok(json!({"status":"cancelled"}));};
    let text=render_srt(&transcript)?;write_new(&path,&text)?;Ok(json!({"status":"saved","path":path}))
}
fn timestamp(seconds:f64)->Result<String,String>{
    if !seconds.is_finite()||seconds<0.0||seconds>35_999_999.0{return Err("字幕时间无效".into());}
    let ms=(seconds*1000.0).round() as u64;
    Ok(format!("{:02}:{:02}:{:02},{:03}",ms/3_600_000,(ms/60_000)%60,(ms/1000)%60,ms%1000))
}
pub(crate) fn render_srt(transcript:&Value)->Result<String,String>{
    let rows=transcript.get("segments").and_then(Value::as_array).ok_or("字幕结果不可用")?;
    if rows.is_empty()||rows.len()>100_000{return Err("字幕条数无效".into());}
    let mut output=String::new();
    for (index,row) in rows.iter().enumerate(){
        let start=row.get("start").and_then(Value::as_f64).ok_or("字幕开始时间无效")?;
        let end=row.get("end").and_then(Value::as_f64).ok_or("字幕结束时间无效")?;
        let text=row.get("text").and_then(Value::as_str).ok_or("字幕文本无效")?.trim();
        if end<start||text.is_empty()||text.contains('\0'){return Err("字幕内容无效".into());}
        let text=text.replace("\r\n","\n").replace('\r',"\n");
        if text.split('\n').any(|line|line.trim().is_empty()){return Err("字幕含空行，无法安全保存为 SRT".into());}
        output.push_str(&format!("{}\n{} --> {}\n{}\n\n",index+1,timestamp(start)?,timestamp(end)?,text));
        if output.len()>32*1024*1024{return Err("字幕结果过大".into());}
    }
    Ok(output)
}
fn write_new(path:&std::path::Path,text:&str)->Result<(),String>{
    let mut out=OpenOptions::new().write(true).create_new(true).open(path).map_err(|e|if e.kind()==std::io::ErrorKind::AlreadyExists{"文件已存在，请选择新文件名".to_string()}else{format!("无法创建字幕文件：{e}")})?;
    out.write_all(text.as_bytes()).and_then(|_|out.flush()).map_err(|e|format!("写入字幕文件未完成：{e}"))
}

#[cfg(test)] mod tests{
    use super::*;
    #[test]fn renders_two_line_subtitles_and_validates_times(){
        let value=json!({"segments":[{"start":5.25,"end":6.75,"text":"原文\ntranslation"}]});
        assert_eq!(render_srt(&value).unwrap(),"1\n00:00:05,250 --> 00:00:06,750\n原文\ntranslation\n\n");
        assert!(render_srt(&json!({"segments":[{"start":2,"end":1,"text":"x"}]})).is_err());
        assert!(render_srt(&json!({"segments":[{"start":0,"end":1,"text":"a\0b"}]})).is_err());
        assert!(render_srt(&json!({"segments":[{"start":0,"end":1,"text":"a\n\nb"}]})).is_err());
    }
    #[test]fn existing_file_is_never_overwritten(){
        let name=format!("opencc-srt-{}-{}.srt",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
        let path=std::env::temp_dir().join(name);
        std::fs::write(&path,b"user-owned").unwrap();
        assert!(write_new(&path,"replacement").is_err());
        assert_eq!(std::fs::read(&path).unwrap(),b"user-owned");
        std::fs::remove_file(path).unwrap();
    }
}
