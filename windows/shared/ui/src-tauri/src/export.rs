use serde_json::{json,Value};
use std::{ffi::OsString,fs::OpenOptions,io::Write,mem::size_of,os::windows::ffi::OsStringExt};
use windows_sys::Win32::UI::Controls::Dialogs::{CommDlgExtendedError,GetOpenFileNameW,GetSaveFileNameW,OPENFILENAMEW,OFN_EXPLORER,OFN_NOCHANGEDIR,OFN_PATHMUSTEXIST,OFN_FILEMUSTEXIST};

pub fn choose_media(owner:isize,title:String)->Result<Option<std::path::PathBuf>,String>{
    if title.is_empty()||title.len()>2048||title.contains('\0'){return Err("Invalid media picker title".into());}
    let mut file=vec![0u16;32768];let title:Vec<u16>=title.encode_utf16().chain(std::iter::once(0)).collect();
    let mut dialog=OPENFILENAMEW::default();dialog.lStructSize=size_of::<OPENFILENAMEW>() as u32;dialog.hwndOwner=owner as *mut std::ffi::c_void;
    dialog.lpstrFile=file.as_mut_ptr();dialog.nMaxFile=file.len() as u32;dialog.lpstrTitle=title.as_ptr();dialog.Flags=OFN_EXPLORER|OFN_NOCHANGEDIR|OFN_PATHMUSTEXIST|OFN_FILEMUSTEXIST;
    if unsafe{GetOpenFileNameW(&mut dialog)}==0{let code=unsafe{CommDlgExtendedError()};return if code==0{Ok(None)}else{Err(format!("Media picker failed ({code})"))};}
    let end=file.iter().position(|&c|c==0).ok_or("Invalid media path")?;let path=std::path::PathBuf::from(OsString::from_wide(&file[..end]));
    if !path.is_absolute()||!path.is_file(){return Err("Selected input media is unavailable".into());}Ok(Some(path))
}

pub fn choose_folder(owner: isize, title: String) -> Result<Option<std::path::PathBuf>, String> {
    choose_preference_folder(owner, title, false)
}

pub fn choose_preference_folder(owner: isize, title: String, allow_path: bool) -> Result<Option<std::path::PathBuf>, String> {
    use windows_sys::Win32::{
        System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED},
        UI::Shell::{SHBrowseForFolderW, SHGetPathFromIDListEx, BROWSEINFOW, BIF_RETURNONLYFSDIRS, BIF_NEWDIALOGSTYLE, BIF_EDITBOX, BIF_VALIDATE, BFFM_VALIDATEFAILEDW},
    };

    if title.is_empty() || title.len() > 2048 || title.contains('\0') {
        return Err("Invalid folder picker title".into());
    }
    let title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let mut display_name = [0u16; 260];
    let mut path = vec![0u16; 32768];
    // For a mistyped Live path keep the picker open. Never commit the
    // previously highlighted folder as a substitute for the requested one.
    unsafe extern "system" fn validate(_: *mut std::ffi::c_void, msg: u32, _: isize, _: isize) -> i32 {
        i32::from(msg == BFFM_VALIDATEFAILEDW)
    }
    let browse = BROWSEINFOW {
        hwndOwner: owner as *mut std::ffi::c_void,
        pszDisplayName: display_name.as_mut_ptr(),
        lpszTitle: title.as_ptr(),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE |
            if allow_path { BIF_EDITBOX | BIF_VALIDATE } else { 0 },
        lpfn: if allow_path { Some(validate) } else { None },
        ..Default::default()
    };
    unsafe {
        if CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) < 0 {
            return Err("Folder picker is unavailable".into());
        }
        let selected = SHBrowseForFolderW(&browse);
        let result = if selected.is_null() {
            Ok(None)
        } else {
            let resolved = SHGetPathFromIDListEx(selected, path.as_mut_ptr(), path.len() as u32, 0);
            CoTaskMemFree(selected.cast());
            if resolved == 0 {
                Err("Selected folder is unavailable".into())
            } else {
                let end = path.iter().position(|&ch| ch == 0).unwrap_or(path.len());
                Ok(Some(std::path::PathBuf::from(OsString::from_wide(&path[..end]))))
            }
        };
        CoUninitialize();
        result
    }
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

fn choose_export(owner:isize,initial:Option<&std::path::Path>,filename:&std::ffi::OsStr,
    filter:&str,extension:&str,title:&str)->Result<Option<std::path::PathBuf>,String>{
    let mut file=vec![0u16;32768];
    let filter:Vec<u16>=filter.encode_utf16().collect();
    let ext:Vec<u16>=extension.encode_utf16().collect();
    let title:Vec<u16>=title.encode_utf16().collect();
    let mut dialog=OPENFILENAMEW::default();
    dialog.lStructSize=size_of::<OPENFILENAMEW>() as u32;dialog.hwndOwner=owner as *mut std::ffi::c_void;dialog.lpstrFilter=filter.as_ptr();dialog.lpstrFile=file.as_mut_ptr();dialog.nMaxFile=file.len() as u32;
    dialog.lpstrDefExt=ext.as_ptr();if !title.is_empty(){dialog.lpstrTitle=title.as_ptr();}dialog.Flags=OFN_EXPLORER|OFN_NOCHANGEDIR|OFN_PATHMUSTEXIST;
    let initial_directory=initial.map(|path|{
        use std::os::windows::ffi::OsStrExt;
        let filename:Vec<u16>=path.join(filename).as_os_str().encode_wide().collect();
        if filename.len()<file.len(){file[..filename.len()].copy_from_slice(&filename);}
        path.as_os_str().encode_wide().chain(std::iter::once(0)).collect::<Vec<_>>()
    });
    if let Some(directory)=&initial_directory{dialog.lpstrInitialDir=directory.as_ptr();}
    let chosen=unsafe{GetSaveFileNameW(&mut dialog)};
    if chosen==0{let code=unsafe{CommDlgExtendedError()};return if code==0{Ok(None)}else{Err(format!("无法打开保存窗口 ({code})"))};}
    let end=file.iter().position(|&c|c==0).ok_or("保存路径无效")?;
    let path=std::path::PathBuf::from(OsString::from_wide(&file[..end]));
    Ok(Some(path))
}

pub fn choose_recording(owner:isize, suggested:&std::path::Path, paired:bool)->Result<Option<std::path::PathBuf>,()>{
    if suggested.extension().is_some_and(|ext|ext.eq_ignore_ascii_case("mp3")) {
        let filter=if paired {"MP3 + SRT (*.mp3)\0*.mp3\0\0"} else {"MP3 (*.mp3)\0*.mp3\0\0"};
        return choose_export(owner,suggested.parent(),suggested.file_name().ok_or(())?,filter,"mp3\0","").map_err(|_|());
    }
    let filter=if paired {"WAV + SRT (*.wav)\0*.wav\0\0"} else {"WAV (*.wav)\0*.wav\0\0"};
    choose_export(owner,suggested.parent(),suggested.file_name().ok_or(())?,filter,"wav\0","").map_err(|_|())
}

// User chooses a new file. create_new prevents overwriting a user document,
// even if a destination appears after the dialog closes.
pub fn save_srt(transcript:Value,owner:isize)->Result<Value,String>{
    let text=render_srt(&transcript)?;
    let Some(path)=choose_export(owner,crate::folder_preferences::subtitle_directory().as_deref(),
        std::ffi::OsStr::new("OpenCC.srt"),"SubRip 字幕 (*.srt)\0*.srt\0\0","srt\0","保存为新的字幕文件\0")?
        else {return Ok(json!({"status":"cancelled"}));};
    if !path.is_absolute()||path.extension().and_then(|x|x.to_str()).is_none_or(|x|!x.eq_ignore_ascii_case("srt")){return Err("请选择新的 .srt 文件".into())}
    write_new(&path,&text)?;
    Ok(json!({"status":"saved","path":path.to_string_lossy()}))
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
