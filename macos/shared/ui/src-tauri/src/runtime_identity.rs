use crate::audio::file_sha256;
use std::{fs,os::unix::fs::MetadataExt,path::PathBuf,sync::Mutex};

#[derive(Clone,Debug,PartialEq,Eq)]
struct Stamp {dev:u64,ino:u64,len:u64,mtime:i64,mtime_ns:i64,ctime:i64,ctime_ns:i64,mode:u32,uid:u32,gid:u32}
impl Stamp {
    fn of(m:&fs::Metadata)->Self{Self{dev:m.dev(),ino:m.ino(),len:m.len(),mtime:m.mtime(),mtime_ns:m.mtime_nsec(),ctime:m.ctime(),ctime_ns:m.ctime_nsec(),mode:m.mode(),uid:m.uid(),gid:m.gid()}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Identity {path:PathBuf,expected:String,target:Stamp,link:Option<Stamp>}
static VERIFIED:Mutex<Option<Vec<Identity>>>=Mutex::new(None);
fn identities(files:&[(PathBuf,String)])->Result<Vec<Identity>,String>{
    files.iter().map(|(path,expected)|{
        let link=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
        let target=fs::metadata(path).map_err(|e|e.to_string())?;
        if !target.is_file(){return Err("运行时文件不可用".into());}
        Ok(Identity{path:path.clone(),expected:expected.clone(),target:Stamp::of(&target),link:link.file_type().is_symlink().then(||Stamp::of(&link))})
    }).collect()
}
// The catalogue read already verifies this same runtime before controls become
// available. Reuse only that complete hash result while every declared path,
// expected SHA, target/link identity and change time remains exactly unchanged.
// A changed or replaced file goes through the original full SHA verification.
pub fn verify(files:&[(PathBuf,String)])->Result<(),String>{
    let mut cached=VERIFIED.lock().map_err(|_|"运行时校验状态不可用")?;
    let result=(||{
        let before=identities(files)?;
        if cached.as_ref()!=Some(&before){
            *cached=None;
            for (path,expected) in files{
                if file_sha256(path)?!=*expected{return Err("任务运行时身份不匹配".into());}
            }
        }
        if identities(files)?!=before{return Err("运行时文件在校验期间发生变化".into());}
        *cached=Some(before);Ok(())
    })();
    if result.is_err(){*cached=None;}result
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn unchanged_reuse_and_changed_replaced_expected_or_missing_file_recheck(){
        let root=std::env::temp_dir().join(format!("opencc-runtime-identity-{}",std::process::id()));
        fs::create_dir(&root).unwrap();let file=root.join("runtime");fs::write(&file,b"original").unwrap();
        let original=file_sha256(&file).unwrap();let files=vec![(file.clone(),original.clone())];
        verify(&files).unwrap();verify(&files).unwrap();
        let modified=fs::metadata(&file).unwrap().modified().unwrap();
        fs::write(&file,b"tampered").unwrap();fs::File::options().write(true).open(&file).unwrap().set_times(fs::FileTimes::new().set_modified(modified)).unwrap();
        assert!(verify(&files).is_err(),"same length and restored mtime must still rehash");
        fs::write(&file,b"original").unwrap();verify(&files).unwrap();
        let replacement=root.join("replacement");fs::write(&replacement,b"replaced").unwrap();fs::rename(&replacement,&file).unwrap();
        assert!(verify(&files).is_err(),"replaced inode must rehash");
        let new_sha=file_sha256(&file).unwrap();verify(&[(file.clone(),new_sha)]).unwrap();
        assert!(verify(&files).is_err(),"changed expected SHA must not reuse cache");
        fs::remove_file(&file).unwrap();assert!(verify(&files).is_err());
        fs::remove_dir(&root).unwrap();
    }
}
