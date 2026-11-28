use super::{process, Result};
use serde_json::{json, Value};
use std::{path::{Path, PathBuf}, sync::atomic::AtomicBool};

pub(super) fn check_youtube(
    url: &url::Url,
    directory: &Path,
    cancelled: &AtomicBool,
    notify: &impl Fn(&str, Value),
) -> Result<()> {
    if !is_youtube(url) {
        return Ok(());
    }
    // The borrowed system HTTPS client must not override a proxy route that the
    // pinned downloader could use. An unknown client or result defers to it.
    if std::env::vars_os().any(|(key, value)| {
        !value.is_empty() && matches!(key.to_string_lossy().to_ascii_lowercase().as_str(),
            "http_proxy" | "https_proxy" | "all_proxy")
    }) {
        return Ok(());
    }
    let Some(executable) = platform::direct_curl() else {
        return Ok(());
    };
    if !executable.is_file() {
        return Ok(());
    }
    notify("checking-connection", json!({}));
    let mut args = [
        "--disable", "--silent", "--head", "--output",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "--proto", "=http,https", "--connect-timeout", "4", "--max-time", "5",
        "--write-out", "%{exitcode} %{http_code} %{time_namelookup} %{time_connect} %{time_appconnect}\\n",
        "--",
    ].map(str::to_owned).to_vec();
    // No cookies, redirect following, video ID, or query is sent by this check.
    args.push(format!("{}/", url.origin().ascii_serialization()));
    let mut metrics = None;
    let result = process::run(
        &executable, &args, directory, cancelled, process::Options::connectivity(),
        |activity| {
            if let process::Activity::Line { bytes, stderr: false } = activity {
                metrics = std::str::from_utf8(bytes).ok().and_then(|line|
                    classify(line, url.scheme() == "https"));
            }
            Ok(())
        },
    );
    match result {
        Err(error @ ("cancelled" | "url_process_cleanup_pending")) => Err(error),
        Err("url_tool_process_failed") => {
            if let Some((phase, curl_code)) = metrics {
                notify("connection-failed", json!({"stage":phase, "transportCode":curl_code}));
                Err("url_youtube_unreachable")
            } else {
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

pub(super) fn is_youtube(url: &url::Url) -> bool {
    let host = url.host_str().unwrap_or("").trim_end_matches('.');
    host == "youtu.be" || host == "youtube.com" || host.ends_with(".youtube.com")
}

// Match an actual transport failure on the primary YouTube page request,
// including when the existing downloader is using a configured proxy.
pub(super) fn downloader_failure(line: &[u8]) -> Option<&'static str> {
    let line = std::str::from_utf8(line).ok()?.to_ascii_lowercase();
    if !line.contains("[youtube]") || !line.contains("unable to download webpage")
        || line.contains("http error") || line.contains("certificate verif") {
        return None;
    }
    if ["getaddrinfo failed", "name or service not known", "temporary failure in name resolution", "no such host is known"]
        .iter().any(|phrase| line.contains(phrase)) {
        Some("dns")
    } else if ["connection refused", "network is unreachable", "connect timeout", "connection timed out"]
        .iter().any(|phrase| line.contains(phrase)) {
        Some("connect")
    } else if line.contains("handshake timed out") {
        Some("tls")
    } else {
        None
    }
}

// A status line or completed transport is evidence of reaching the site,
// including when it subsequently stalls or rejects the request.
fn classify(line: &str, https: bool) -> Option<(&'static str, u16)> {
    let mut fields = line.split_whitespace();
    let code = fields.next()?.parse::<u16>().ok()?;
    let status = fields.next()?.parse::<u16>().ok()?;
    let dns = fields.next()?.parse::<f64>().ok()?;
    let tcp = fields.next()?.parse::<f64>().ok()?;
    let tls = fields.next()?.parse::<f64>().ok()?;
    if fields.next().is_some() || ![dns, tcp, tls].iter().all(|t| t.is_finite() && *t >= 0.0) {
        return None;
    }
    if status != 0 || if https { tls > 0.0 } else { tcp > 0.0 } {
        return None;
    }
    let phase = match code {
        6 => "dns",
        7 => "connect",
        35 if https => "tls",
        28 if tcp > 0.0 && https => "tls",
        28 if dns > 0.0 => "connect",
        28 => "resolve-or-connect",
        _ => return None,
    };
    Some((phase, code))
}

#[cfg(windows)]
mod platform {
    use super::PathBuf;

    #[repr(C)]
    struct IeProxy {
        auto_detect: i32,
        script: *mut u16,
        proxy: *mut u16,
        bypass: *mut u16,
    }
    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpGetIEProxyConfigForCurrentUser(config: *mut IeProxy) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalFree(ptr: *mut u16) -> *mut u16;
        fn GetSystemDirectoryW(buffer: *mut u16, capacity: u32) -> u32;
    }

    pub(super) fn direct_curl() -> Option<PathBuf> {
        use std::os::windows::ffi::OsStringExt;
        let mut proxy = IeProxy { auto_detect: 0, script: std::ptr::null_mut(),
            proxy: std::ptr::null_mut(), bypass: std::ptr::null_mut() };
        // Read-only inspection. The downloader can use an explicit OS proxy even
        // when curl, which only inherits proxy environment variables, cannot.
        if unsafe { WinHttpGetIEProxyConfigForCurrentUser(&mut proxy) } == 0 {
            return None;
        }
        let configured = proxy.auto_detect != 0 ||
            unsafe { [proxy.proxy, proxy.script].iter().any(|ptr| !ptr.is_null() && **ptr != 0) };
        for ptr in [proxy.script, proxy.proxy, proxy.bypass].into_iter().filter(|ptr| !ptr.is_null()) {
            unsafe { GlobalFree(ptr); }
        }
        if configured {
            return None;
        }
        let mut directory = [0_u16; 32768];
        let length = unsafe { GetSystemDirectoryW(directory.as_mut_ptr(), directory.len() as u32) } as usize;
        if length == 0 || length >= directory.len() {
            return None;
        }
        Some(PathBuf::from(std::ffi::OsString::from_wide(&directory[..length])).join("curl.exe"))
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::PathBuf;
    use std::ffi::{c_char, c_void};
    type Ref = *const c_void;
    #[link(name = "SystemConfiguration", kind = "framework")]
    extern "C" { fn SCDynamicStoreCopyProxies(store: Ref) -> Ref; }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(allocator: Ref, ptr: *const c_char, encoding: u32) -> Ref;
        fn CFDictionaryGetValue(dict: Ref, key: Ref) -> Ref;
        fn CFNumberGetTypeID() -> usize;
        fn CFBooleanGetTypeID() -> usize;
        fn CFGetTypeID(value: Ref) -> usize;
        fn CFNumberGetValue(number: Ref, kind: isize, value: *mut i32) -> u8;
        fn CFBooleanGetValue(value: Ref) -> u8;
        fn CFRelease(value: Ref);
    }

    pub(super) fn direct_curl() -> Option<PathBuf> {
        unsafe {
            let proxies = SCDynamicStoreCopyProxies(std::ptr::null());
            if proxies.is_null() {
                return None;
            }
            let configured = [
                b"HTTPEnable\0" as &[u8], b"HTTPSEnable\0", b"SOCKSEnable\0",
                b"ProxyAutoConfigEnable\0", b"ProxyAutoDiscoveryEnable\0",
            ].iter().any(|name| {
                let key = CFStringCreateWithCString(std::ptr::null(), name.as_ptr().cast(), 0x0800_0100);
                if key.is_null() {
                    return true;
                }
                let value = CFDictionaryGetValue(proxies, key);
                CFRelease(key);
                if value.is_null() {
                    return false;
                }
                match CFGetTypeID(value) {
                    id if id == CFNumberGetTypeID() => {
                        let mut enabled = 0;
                        CFNumberGetValue(value, 3, &mut enabled) == 0 || enabled != 0
                    }
                    id if id == CFBooleanGetTypeID() => CFBooleanGetValue(value) != 0,
                    _ => true,
                }
            });
            CFRelease(proxies);
            (!configured).then(|| PathBuf::from("/usr/bin/curl"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{classify, downloader_failure, is_youtube};
    #[test]
    fn classifies_only_failures_before_connection() {
        assert_eq!(classify("6 000 0 0 0", true), Some(("dns", 6)));
        assert_eq!(classify("7 000 0.014 0 0", true), Some(("connect", 7)));
        assert_eq!(classify("28 000 0.014 0.22 0", true), Some(("tls", 28)));
        assert_eq!(classify("28 000 0.014 0 0", true), Some(("connect", 28)));
        assert_eq!(classify("28 000 0 0 0", true), Some(("resolve-or-connect", 28)));
        for connected in ["28 000 0.014 0.22 0.45", "0 403 0.014 0.22 0.45", "60 000 0.014 0.22 0"] {
            assert_eq!(classify(connected, true), None);
        }
        assert_eq!(classify("28 000 0.014 0.22 0", false), None);
        assert_eq!(classify("Unknown curl version", true), None);
    }

    #[test]
    fn respects_the_actual_site_and_keeps_response_failures_distinct() {
        for host in ["www.youtube.com", "m.youtube.com.", "youtu.be"] {
            assert!(is_youtube(&url::Url::parse(&format!("https://{host}/")).unwrap()));
        }
        assert!(!is_youtube(&url::Url::parse("https://youtube.com.example.org/").unwrap()));
        assert_eq!(downloader_failure(b"WARNING: [youtube] abc: Unable to download webpage: [Errno 61] Connection refused. Retrying"), Some("connect"));
        assert_eq!(downloader_failure(b"ERROR: [youtube] abc: Unable to download webpage: getaddrinfo failed"), Some("dns"));
        assert_eq!(downloader_failure(b"WARNING: [youtube] abc: Unable to download webpage: handshake timed out"), Some("tls"));
        for line in [b"ERROR: [youtube] abc: Unable to download webpage: The read operation timed out".as_slice(),
            b"ERROR: [youtube] abc: Unable to download webpage: HTTP Error 403: Forbidden",
            b"ERROR: [youtube] abc: This video is unavailable",
            b"ERROR: [vimeo] abc: Unable to download webpage: No such host is known"] {
            assert_eq!(downloader_failure(line), None);
        }
    }
}
