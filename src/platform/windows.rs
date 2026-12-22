//! Windows adapter. Keep all Win32 calls and unsafe blocks in this module.

use std::io;
use std::mem::zeroed;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};

use eframe::egui;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VK_F9,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, WM_HOTKEY, WM_QUIT,
};

use super::{DesktopPlatform, PlatformError};
use crate::core::image::RgbaImage;

const HOTKEY_ID: i32 = 1;

/// Owns a Win32 message thread so F9 works even while the egui window is hidden.
pub struct HotkeyService {
    activated: Arc<AtomicBool>,
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl HotkeyService {
    pub fn start(ctx: egui::Context) -> io::Result<Self> {
        let activated = Arc::new(AtomicBool::new(false));
        let thread_activated = Arc::clone(&activated);
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);

        let thread = thread::Builder::new()
            .name("stirrup-hotkey".into())
            .spawn(move || {
                // A thread message queue must exist before another thread can post WM_QUIT.
                let mut message: MSG = unsafe { zeroed() };
                unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE) };

                let thread_id = unsafe { GetCurrentThreadId() };
                if unsafe { RegisterHotKey(null_mut(), HOTKEY_ID, MOD_NOREPEAT, VK_F9 as u32) } == 0
                {
                    let _ = ready_tx.send(Err(io::Error::last_os_error()));
                    return;
                }
                let _ = ready_tx.send(Ok(thread_id));

                loop {
                    let status = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
                    if status <= 0 {
                        break;
                    }
                    if message.message == WM_HOTKEY && message.wParam == HOTKEY_ID as usize {
                        thread_activated.store(true, Ordering::Release);
                        ctx.request_repaint();
                    }
                }

                unsafe { UnregisterHotKey(null_mut(), HOTKEY_ID) };
            })?;

        let thread_id = match ready_rx.recv() {
            Ok(Ok(thread_id)) => thread_id,
            Ok(Err(error)) => {
                let _ = thread.join();
                return Err(error);
            }
            Err(_) => {
                let _ = thread.join();
                return Err(io::Error::other("F9 hotkey thread stopped during startup"));
            }
        };

        Ok(Self {
            activated,
            thread_id,
            thread: Some(thread),
        })
    }

    pub fn take_activation(&self) -> bool {
        self.activated.swap(false, Ordering::AcqRel)
    }
}

impl Drop for HotkeyService {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            // If posting fails, dropping the handle avoids blocking app shutdown.
            if unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) } != 0 {
                let _ = thread.join();
            }
        }
    }
}

pub struct WindowsPlatform;

impl DesktopPlatform for WindowsPlatform {
    fn capture_desktop(&self) -> Result<RgbaImage, PlatformError> {
        Err(PlatformError::NotImplemented("desktop pixel capture"))
    }

    fn copy_image(&self, _image: &RgbaImage) -> Result<(), PlatformError> {
        Err(PlatformError::NotImplemented("CF_DIBV5 clipboard transfer"))
    }
}
