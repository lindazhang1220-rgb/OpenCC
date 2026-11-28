//! macOS-only, process-bound transport primitive for an OpenCC host adapter.
//! This does not by itself install, launch, sign, or integrate a host.
#![cfg(target_os = "macos")]

use std::fs::{self, DirBuilder, File};
use std::io::{self, BufRead, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

pub const MAX_FRAME: usize = 16 * 1024 * 1024;
const SOL_LOCAL: i32 = 0;
const LOCAL_PEERPID: i32 = 2;

unsafe extern "C" {
    fn geteuid() -> u32;
    fn getpeereid(fd: i32, uid: *mut u32, gid: *mut u32) -> i32;
    fn getsockopt(fd: i32, level: i32, name: i32, value: *mut i32, len: *mut u32) -> i32;
}

fn deny(message: &'static str) -> io::Error { io::Error::new(io::ErrorKind::PermissionDenied, message) }

/// Verifies kernel-reported identity, not an identity supplied in JSON.
pub fn verify_peer(stream: &UnixStream, expected_pid: u32, expected_uid: u32) -> io::Result<()> {
    let (mut uid, mut gid) = (0u32, 0u32);
    if unsafe { getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) } != 0 { return Err(io::Error::last_os_error()); }
    let mut pid = 0i32;
    let mut len = std::mem::size_of::<i32>() as u32;
    if unsafe { getsockopt(stream.as_raw_fd(), SOL_LOCAL, LOCAL_PEERPID, &mut pid, &mut len) } != 0 { return Err(io::Error::last_os_error()); }
    if len as usize != std::mem::size_of::<i32>() || pid <= 0 || pid as u32 != expected_pid || uid != expected_uid {
        return Err(deny("local peer identity mismatch"));
    }
    Ok(())
}

/// The owner-only directory is unique; no socket is placed in a shared directory.
pub struct Listener { listener: UnixListener, directory: PathBuf, socket: PathBuf, dir_id: (u64,u64), socket_id: (u64,u64) }
impl Listener {
    pub fn bind() -> io::Result<Self> {
        let mut bytes=[0u8;16]; File::open("/dev/urandom")?.read_exact(&mut bytes)?;
        let random:String=bytes.iter().map(|x|format!("{x:02x}")).collect();
        let directory=Path::new("/private/tmp").join(format!("opencc-{}-{random}",unsafe{geteuid()}));
        DirBuilder::new().mode(0o700).create(&directory)?;
        let dir=fs::symlink_metadata(&directory)?;
        if !dir.is_dir() || dir.uid()!=unsafe{geteuid()} || dir.permissions().mode()&0o777!=0o700 { return Err(deny("private channel directory invalid")); }
        let socket=directory.join("s");
        let listener=match UnixListener::bind(&socket){Ok(v)=>v,Err(e)=>{let _=fs::remove_dir(&directory);return Err(e)}};
        let meta=fs::symlink_metadata(&socket)?;
        if !meta.file_type().is_socket() || meta.uid()!=unsafe{geteuid()} {return Err(deny("channel socket invalid"));}
        listener.set_nonblocking(true)?;
        Ok(Self{listener,directory,socket,dir_id:(dir.dev(),dir.ino()),socket_id:(meta.dev(),meta.ino())})
    }
    pub fn path(&self)->&Path { &self.socket }
    pub fn accept(&self,expected_pid:u32,expected_uid:u32,timeout:Duration)->io::Result<UnixStream>{
        let until=Instant::now()+timeout;
        loop {
            match self.listener.accept(){
                Ok((stream,_))=>{verify_peer(&stream,expected_pid,expected_uid)?;return Ok(stream)},
                Err(e) if e.kind()==io::ErrorKind::WouldBlock && Instant::now()<until=>thread::sleep(Duration::from_millis(5)),
                Err(e) if e.kind()==io::ErrorKind::WouldBlock=>return Err(io::Error::new(io::ErrorKind::TimedOut,"local channel accept timed out")),
                Err(e)=>return Err(e),
            }
        }
    }
}
/// Connect only to an owner-private socket and authenticate the host process.
pub fn connect_verified(path:&Path,expected_pid:u32,expected_uid:u32)->io::Result<UnixStream>{
    let parent=path.parent().ok_or_else(||deny("invalid channel path"))?;
    let name=parent.file_name().and_then(|s|s.to_str()).unwrap_or("");
    let prefix=format!("opencc-{expected_uid}-");
    let suffix=name.strip_prefix(&prefix).unwrap_or("");
    if parent.parent()!=Some(Path::new("/private/tmp"))||path.file_name().and_then(|s|s.to_str())!=Some("s")||suffix.len()!=32||!suffix.bytes().all(|b|b.is_ascii_hexdigit()&&(!b.is_ascii_alphabetic()||b.is_ascii_lowercase())){return Err(deny("invalid private channel path"));}
    let dir=fs::symlink_metadata(parent)?;let socket=fs::symlink_metadata(path)?;
    if !dir.is_dir()||dir.uid()!=expected_uid||dir.permissions().mode()&0o777!=0o700||!socket.file_type().is_socket()||socket.uid()!=expected_uid{return Err(deny("invalid private channel ownership"));}
    let stream=UnixStream::connect(path)?;verify_peer(&stream,expected_pid,expected_uid)?;
    let dir_after=fs::symlink_metadata(parent)?;let socket_after=fs::symlink_metadata(path)?;
    if (dir.dev(),dir.ino())!=(dir_after.dev(),dir_after.ino())||(socket.dev(),socket.ino())!=(socket_after.dev(),socket_after.ino()) {return Err(deny("channel identity changed"));}
    Ok(stream)
}
impl Drop for Listener {
    fn drop(&mut self) {
        if fs::symlink_metadata(&self.directory).is_ok_and(|m|m.is_dir()&&(m.dev(),m.ino())==self.dir_id)
            && fs::symlink_metadata(&self.socket).is_ok_and(|m|m.file_type().is_socket()&&(m.dev(),m.ino())==self.socket_id) {
            let _=fs::remove_file(&self.socket);let _=fs::remove_dir(&self.directory);
        }
    }
}

/// One complete UTF-8 JSON line. JSON identity and schema are checked by caller.
pub fn read_frame(reader:&mut impl BufRead)->io::Result<String>{
    let mut bytes=Vec::new();reader.take((MAX_FRAME+1) as u64).read_until(b'\n',&mut bytes)?;
    if bytes.len()>MAX_FRAME||bytes.last()!=Some(&b'\n'){return Err(io::Error::new(io::ErrorKind::InvalidData,"invalid frame length or terminator"));}
    String::from_utf8(bytes).map_err(|_|io::Error::new(io::ErrorKind::InvalidData,"invalid UTF-8"))
}
pub fn write_frame(writer:&mut impl Write,json:&str)->io::Result<()> {
    if json.contains('\n')||json.len()+1>MAX_FRAME{return Err(io::Error::new(io::ErrorKind::InvalidData,"invalid frame"));}
    writer.write_all(json.as_bytes())?;writer.write_all(b"\n")?;writer.flush()
}

#[cfg(test)] mod tests {
    use super::*;
    use std::io::{BufReader,Cursor};
    #[test] fn secure_local_roundtrip_and_cleanup(){
        let listener=Listener::bind().unwrap();let socket=listener.path().to_owned();let peer=socket.clone();
        let worker=thread::spawn(move||{let mut stream=connect_verified(&peer,std::process::id(),unsafe{geteuid()}).unwrap();write_frame(&mut stream,"{\"text\":\"中文😀\"}").unwrap();let mut ack=[0u8;1];stream.read_exact(&mut ack).unwrap();assert_eq!(ack,b"a".as_slice());});
        let mut stream=listener.accept(std::process::id(),unsafe{geteuid()},Duration::from_secs(2)).unwrap();
        assert_eq!(read_frame(&mut BufReader::new(stream.try_clone().unwrap())).unwrap(),"{\"text\":\"中文😀\"}\n");stream.write_all(b"a").unwrap();worker.join().unwrap();
        let dir=socket.parent().unwrap().to_owned();drop(listener);assert!(!socket.exists()&&!dir.exists());
    }
    #[test] fn wrong_pid_and_uid_are_rejected(){let(a,b)=UnixStream::pair().unwrap();let uid=unsafe{geteuid()};verify_peer(&a,std::process::id(),uid).unwrap();assert!(verify_peer(&a,std::process::id()+1,uid).is_err());assert!(verify_peer(&b,std::process::id(),uid.wrapping_add(1)).is_err());}
    #[test] fn malformed_frames_fail(){assert!(read_frame(&mut Cursor::new(vec![0xff,b'\n'])).is_err());assert!(read_frame(&mut Cursor::new(b"unfinished".to_vec())).is_err());assert!(write_frame(&mut Vec::new(),"bad\nline").is_err());let mut data=vec![b'x';MAX_FRAME];data.push(b'\n');assert!(read_frame(&mut Cursor::new(data)).is_err());assert!(connect_verified(Path::new("/tmp/fake/s"),std::process::id(),unsafe{geteuid()}).is_err());}
}
