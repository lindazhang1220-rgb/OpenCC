//! Endpoint changes invalidate discovery only. Never select a device or open a stream here.
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc, Once,
    },
    time::Duration,
};
use tauri::{Emitter, WebviewWindow, WindowEvent};
use windows::{
    core::{implement, Result, PCWSTR},
    Win32::{
        Foundation::PROPERTYKEY,
        Media::Audio::{
            eConsole, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
            IMMNotificationClient_Impl, MMDeviceEnumerator, DEVICE_STATE,
        },
        System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED},
    },
};

#[implement(IMMNotificationClient)]
struct Changes(SyncSender<()>);

impl Changes_Impl {
    fn invalidate(&self) -> Result<()> {
        // A single plug event often produces several callbacks. Core Audio
        // callbacks must not wait for a scan or call back into the enumerator.
        let _ = self.0.try_send(());
        Ok(())
    }
}

impl IMMNotificationClient_Impl for Changes_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.invalidate()
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.invalidate()
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.invalidate()
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, role: ERole, _: &PCWSTR) -> Result<()> {
        if role == eConsole { self.invalidate() } else { Ok(()) }
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

fn subscribed(tx: SyncSender<()>, run: impl FnOnce(&IMMNotificationClient)) -> Result<()> {
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) { unsafe { CoUninitialize() } }
    }
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()?; }
    let _apartment = Apartment;
    let devices: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
    let listener: IMMNotificationClient = Changes(tx).into();
    unsafe { devices.RegisterEndpointNotificationCallback(&listener)?; }
    run(&listener);
    unsafe { devices.UnregisterEndpointNotificationCallback(&listener) }
}

fn dispatch(rx: Receiver<()>, closed: &AtomicBool, mut notify: impl FnMut()) {
    while rx.recv().is_ok() && !closed.load(Ordering::Acquire) {
        std::thread::sleep(Duration::from_millis(120));
        let _ = rx.try_recv();
        if closed.load(Ordering::Acquire) { break; }
        notify();
    }
}

pub(super) fn observe(window: &WebviewWindow) {
    // The desktop has one main window and mutually exclusive workspaces.
    static START: Once = Once::new();
    START.call_once(|| {
        let (tx, rx) = mpsc::sync_channel(1);
        let closed = Arc::new(AtomicBool::new(false));
        let end = closed.clone();
        let wake = tx.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                end.store(true, Ordering::Release);
                let _ = wake.try_send(());
            }
        });
        let owner = window.clone();
        // Registration failure leaves ordinary focus and picker refresh available.
        let _ = std::thread::Builder::new().name("OpenCC audio devices".into()).spawn(move || {
            let _ = subscribed(tx, |_| dispatch(rx, &closed, || {
                let _ = owner.emit("opencc-live-endpoints", ());
            }));
        });
    });
}

#[test]
#[ignore = "requires Windows Core Audio, no device or permission changes"]
fn endpoint_notice_refreshes_once() {
    use windows::Win32::Media::Audio::{eCapture, eCommunications, eRender, DEVICE_STATE_UNPLUGGED};
    let (tx, rx) = mpsc::sync_channel(1);
    let closed = AtomicBool::new(false);
    let mut count = 0;
    subscribed(tx.clone(), |client| {
        let id = PCWSTR::null();
        unsafe {
            client.OnDefaultDeviceChanged(eRender, eCommunications, id).unwrap();
            assert!(rx.try_recv().is_err());
            client.OnDeviceStateChanged(id, DEVICE_STATE_UNPLUGGED).unwrap();
            client.OnDeviceRemoved(id).unwrap();
            client.OnDeviceAdded(id).unwrap();
            client.OnDefaultDeviceChanged(eCapture, eConsole, id).unwrap();
        }
        dispatch(rx, &closed, || {
            count += 1;
            closed.store(true, Ordering::Release);
            let _ = tx.try_send(());
        });
    }).unwrap();
    assert_eq!(count, 1);
}
