use std::sync::OnceLock;
use windows_sys::Win32::{
    Foundation::{FreeLibrary, HMODULE},
    System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
};

pub fn cuda_device_count() -> u32 {
    static COUNT: OnceLock<u32> = OnceLock::new();
    *COUNT.get_or_init(|| probe_cuda().unwrap_or(0))
}

struct Driver(HMODULE);

impl Drop for Driver {
    fn drop(&mut self) {
        unsafe { FreeLibrary(self.0) };
    }
}

fn probe_cuda() -> Option<u32> {
    let name: Vec<u16> = "nvcuda.dll".encode_utf16().chain([0]).collect();
    // The inference binaries use CUDA 12. Query the installed driver without
    // loading a model or downloading the inference runtime.
    unsafe {
        let handle = LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if handle.is_null() {
            return None;
        }
        let driver = Driver(handle);
        let init = GetProcAddress(driver.0, c"cuInit".as_ptr().cast())?;
        let version = GetProcAddress(driver.0, c"cuDriverGetVersion".as_ptr().cast())?;
        let count = GetProcAddress(driver.0, c"cuDeviceGetCount".as_ptr().cast())?;
        let init: unsafe extern "system" fn(u32) -> i32 = std::mem::transmute(init);
        let version: unsafe extern "system" fn(*mut i32) -> i32 = std::mem::transmute(version);
        let count: unsafe extern "system" fn(*mut i32) -> i32 = std::mem::transmute(count);
        let mut driver_version = 0;
        let mut devices = 0;
        if version(&mut driver_version) != 0 || driver_version < 12000
            || init(0) != 0 || count(&mut devices) != 0
        {
            return None;
        }
        u32::try_from(devices).ok()
    }
}
