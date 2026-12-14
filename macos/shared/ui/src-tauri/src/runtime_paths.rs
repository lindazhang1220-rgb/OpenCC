use serde_json::{json,Value};
use std::{fs,path::{Component,Path,PathBuf},sync::OnceLock};
use std::os::unix::fs::PermissionsExt;

static USER_ROOT:OnceLock<PathBuf>=OnceLock::new();

fn private_directory(path:&Path)->Result<(),String>{
    if !path.is_absolute(){return Err("用户状态目录无效".into());}
    if path.exists(){if !fs::symlink_metadata(path).map_err(|e|e.to_string())?.is_dir(){return Err("用户状态目录无效".into());}}
    else{fs::create_dir_all(path).map_err(|e|e.to_string())?;fs::set_permissions(path,fs::Permissions::from_mode(0o700)).map_err(|e|e.to_string())?;}
    Ok(())
}
pub fn initialize(root:PathBuf)->Result<(),String>{
    private_directory(&root)?;
    let root=fs::canonicalize(root).map_err(|e|e.to_string())?;
    USER_ROOT.set(root).map_err(|_|"用户状态已经初始化".to_string())
}
pub fn user_directory()->Result<&'static Path,String>{
    USER_ROOT.get().map(PathBuf::as_path).ok_or_else(||"用户状态目录未初始化".into())
}
fn inside_bundle(base:&Path,relative:&str)->Result<PathBuf,String>{
    let value=Path::new(relative);
    if relative.is_empty()||relative.contains('\\')||value.is_absolute()||value.components().any(|c|!matches!(c,Component::Normal(_))){return Err("包内资源路径无效".into());}
    let resolved=fs::canonicalize(base.join(value)).map_err(|_|"包内资源不可用")?;
    if !resolved.starts_with(base)||resolved==base{return Err("包内资源越界".into());}Ok(resolved)
}
pub fn default_model_directory()->Result<PathBuf,String>{
    let root=USER_ROOT.get().ok_or("用户状态目录未初始化")?;
    let settings=root.join("settings.json");
    let cache=if settings.exists(){
        if fs::symlink_metadata(&settings).map_err(|e|e.to_string())?.file_type().is_symlink()||fs::metadata(&settings).map_err(|e|e.to_string())?.len()>64*1024{return Err("用户配置文件无效".into());}
        let value:Value=serde_json::from_slice(&fs::read(settings).map_err(|e|e.to_string())?).map_err(|_|"用户配置文件无效")?;
        if value.get("schema").and_then(Value::as_str)!=Some("OpenCC.UserSettings/1"){return Err("用户配置版本无效".into());}
        PathBuf::from(value.get("modelCacheDirectory").and_then(Value::as_str).ok_or("模型缓存目录未配置")?)
    }else{root.join("Models")};
    Ok(cache)
}
pub fn bundle_contents()->Result<PathBuf,String>{
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    let ui_directory=fs::canonicalize(exe.parent().ok_or("应用目录不可用")?).map_err(|e|e.to_string())?;
    ui_directory.ancestors().find(|dir|dir.file_name().and_then(|v|v.to_str())==Some("Contents")&&dir.parent().and_then(Path::extension).and_then(|v|v.to_str())==Some("app"))
        .map(Path::to_path_buf).ok_or_else(||"应用必须位于已安装的 app 包中".into())
}
pub fn configuration()->Result<Value,String>{
    configuration_for(false)
}
pub fn configuration_for(live:bool)->Result<Value,String>{
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    let ui_directory=exe.parent().ok_or("应用目录不可用")?;
    let base=bundle_contents()?;
    let adjacent=ui_directory.join("runtime-layout.json");
    let layout_path=if adjacent.is_file(){adjacent}else{inside_bundle(&base,"Resources/OpenCC/runtime-layout.json")?};
    if fs::metadata(&layout_path).map_err(|_|"运行资源清单不可用")?.len()>256*1024{return Err("运行资源清单过大".into());}
    let layout:Value=serde_json::from_slice(&fs::read(layout_path).map_err(|_|"运行资源清单不可用")?).map_err(|_|"运行资源清单无效")?;
    if layout.get("schema").and_then(Value::as_str)!=Some("OpenCC.MacRuntimeLayout/1")||layout.get("anchor").and_then(Value::as_str)!=Some("bundle-contents"){return Err("运行资源清单版本或锚点无效".into());}
    let get=|key:&str|inside_bundle(&base,layout.get(key).and_then(Value::as_str).ok_or("运行资源清单不完整")?);
    let worker=get("workerExecutable")?;let runner=get("taskHostExecutable")?;let bundle=get("resourceBundleApplicationDirectory")?;
    let root=USER_ROOT.get().ok_or("用户状态目录未初始化")?;
    let selected = if live { crate::folder_preferences::live_model_directory() }
        else { crate::folder_preferences::active_model_directory() };
    let cache=match selected {
        Some(path)=>path,
        None=>default_model_directory()?,
    };
    if !cache.is_absolute(){return Err("模型缓存目录无效".into());}
    crate::folder_preferences::validate_model_directory(&cache)?;
    fs::create_dir_all(&cache).map_err(|e|e.to_string())?;
    let cache=fs::canonicalize(cache).map_err(|e|e.to_string())?;
    crate::folder_preferences::validate_model_directory(&cache)?;
    let provider=root.join("provider");let diagnostics=root.join("diagnostics");
    private_directory(&provider)?;private_directory(&diagnostics)?;
    Ok(json!({"workerExecutable":worker,"taskHostExecutable":runner,"resourceBundleApplicationDirectory":bundle,
        "cacheDirectory":cache,"resourceProviderDirectory":provider,"diagnosticsDirectory":diagnostics,
        "taskHostFiles":layout.get("taskHostFiles").ok_or("任务运行时清单缺失")?}))
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn bundle_paths_reject_absolute_parent_and_external_link(){
        let root=std::env::temp_dir().join(format!("opencc-path-contract-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&root).unwrap();let root=fs::canonicalize(root).unwrap();fs::write(root.join("tool"),b"tool").unwrap();
        assert_eq!(inside_bundle(&root,"tool").unwrap(),root.join("tool"));
        assert!(inside_bundle(&root,"../tool").is_err());assert!(inside_bundle(&root,"/tmp/tool").is_err());
        std::os::unix::fs::symlink("/bin/sh",root.join("outside")).unwrap();assert!(inside_bundle(&root,"outside").is_err());
        fs::remove_file(root.join("outside")).unwrap();fs::remove_file(root.join("tool")).unwrap();fs::remove_dir(root).unwrap();
    }
}
