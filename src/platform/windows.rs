//! Windows adapter. Keep all Win32 calls and unsafe blocks in this module.

use std::io;
use std::mem::zeroed;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};

use eframe::egui;
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP, HDC, HGDIOBJ, ReleaseDC, SRCCOPY,
    SelectObject,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VK_F9,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, GetSystemMetrics, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SM_CXSCREEN,
    SM_CYSCREEN, WM_HOTKEY, WM_QUIT,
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

/// Releases all GDI objects, including on an early error path.
struct CaptureResources {
    screen: HDC,
    memory: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
}

impl Drop for CaptureResources {
    fn drop(&mut self) {
        unsafe {
            if !self.memory.is_null() && !self.previous.is_null() {
                SelectObject(self.memory, self.previous);
            }
            if !self.bitmap.is_null() {
                DeleteObject(self.bitmap);
            }
            if !self.memory.is_null() {
                DeleteDC(self.memory);
            }
            if !self.screen.is_null() {
                ReleaseDC(null_mut(), self.screen);
            }
        }
    }
}

fn capture_primary_monitor() -> Result<RgbaImage, PlatformError> {
    let width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let height = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    if width <= 0 || height <= 0 {
        return Err(PlatformError::InvalidImage);
    }
    let byte_count = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(PlatformError::InvalidImage)?;
    let size_image = u32::try_from(byte_count).map_err(|_| PlatformError::InvalidImage)?;

    let mut resources = CaptureResources {
        screen: null_mut(),
        memory: null_mut(),
        bitmap: null_mut(),
        previous: null_mut(),
    };
    resources.screen = unsafe { GetDC(null_mut()) };
    if resources.screen.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    resources.memory = unsafe { CreateCompatibleDC(resources.screen) };
    if resources.memory.is_null() {
        return Err(io::Error::last_os_error().into());
    }

    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width,
        biHeight: -height, // Top-down rows, matching the UI coordinate system.
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        biSizeImage: size_image,
        ..Default::default()
    };
    let mut bits = null_mut();
    resources.bitmap = unsafe {
        CreateDIBSection(
            resources.screen,
            &info,
            DIB_RGB_COLORS,
            &mut bits,
            null_mut(),
            0,
        )
    };
    if resources.bitmap.is_null() || bits.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    resources.previous = unsafe { SelectObject(resources.memory, resources.bitmap) };
    if resources.previous.is_null() || resources.previous as isize == -1 {
        resources.previous = null_mut();
        return Err(io::Error::last_os_error().into());
    }
    if unsafe {
        BitBlt(
            resources.memory,
            0,
            0,
            width,
            height,
            resources.screen,
            0,
            0,
            SRCCOPY | CAPTUREBLT,
        )
    } == 0
    {
        return Err(io::Error::last_os_error().into());
    }

    let bgra = unsafe { std::slice::from_raw_parts(bits as *const u8, byte_count) };
    RgbaImage::from_bgra(width as u32, height as u32, bgra).ok_or(PlatformError::InvalidImage)
}

impl DesktopPlatform for WindowsPlatform {
    fn capture_desktop(&self) -> Result<RgbaImage, PlatformError> {
        capture_primary_monitor()
    }

    fn copy_image(&self, _image: &RgbaImage) -> Result<(), PlatformError> {
        Err(PlatformError::NotImplemented("CF_DIBV5 clipboard transfer"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_primary_monitor_into_valid_memory_image() {
        let image = WindowsPlatform.capture_desktop().unwrap();
        assert!(image.width > 0 && image.height > 0);
        assert!(image.is_valid());
    }
}
