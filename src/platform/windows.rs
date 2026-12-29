//! Windows adapter. Keep all Win32 calls and unsafe blocks in this module.

use std::io;
use std::mem::zeroed;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{GlobalFree, HGLOBAL};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP, HDC, HGDIOBJ, ReleaseDC, SRCCOPY,
    SelectObject,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Ole::CF_DIB;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetActiveWindow, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VK_F9,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, GetSystemMetrics, HWND_TOPMOST, MSG, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SetWindowPos, WM_HOTKEY, WM_QUIT,
};

use super::{DesktopCapture, DesktopPlatform, PlatformError};
use crate::core::geometry::Rect;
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

impl WindowsPlatform {
    /// Position the hidden borderless window over the entire virtual desktop.
    /// Win32 coordinates are physical pixels, including negative monitor origins.
    pub fn position_overlay(
        &self,
        frame: &eframe::Frame,
        bounds: Rect,
    ) -> Result<(), PlatformError> {
        let window = frame
            .winit_window()
            .ok_or_else(|| io::Error::other("Stirrup window is unavailable"))?;
        let handle = window
            .window_handle()
            .map_err(|error| io::Error::other(error.to_string()))?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return Err(io::Error::other("Stirrup requires a Win32 window").into());
        };
        let hwnd = handle.hwnd.get() as *mut std::ffi::c_void;
        let width = bounds.right - bounds.left;
        let height = bounds.bottom - bounds.top;
        if width <= 0 || height <= 0 {
            return Err(PlatformError::InvalidImage);
        }
        if unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                bounds.left,
                bounds.top,
                width,
                height,
                SWP_NOACTIVATE,
            )
        } == 0
        {
            return Err(io::Error::last_os_error().into());
        }
        Ok(())
    }
}

/// A 32-bit bottom-up BI_RGB DIB. Windows clipboard readers expect the header
/// followed immediately by BGRA rows; the alpha byte is unused for CF_DIB.
fn encode_dib(image: &RgbaImage) -> Result<Vec<u8>, PlatformError> {
    if !image.is_valid() || image.width == 0 || image.height == 0 {
        return Err(PlatformError::InvalidImage);
    }
    let width = i32::try_from(image.width).map_err(|_| PlatformError::InvalidImage)?;
    let height = i32::try_from(image.height).map_err(|_| PlatformError::InvalidImage)?;
    let pixel_bytes = image.pixels.len();
    let image_size = u32::try_from(pixel_bytes).map_err(|_| PlatformError::InvalidImage)?;
    let capacity = 40usize
        .checked_add(pixel_bytes)
        .ok_or(PlatformError::InvalidImage)?;
    let mut dib = Vec::with_capacity(capacity);
    dib.extend_from_slice(&40u32.to_le_bytes()); // BITMAPINFOHEADER size
    dib.extend_from_slice(&width.to_le_bytes());
    dib.extend_from_slice(&height.to_le_bytes()); // positive: bottom-up
    dib.extend_from_slice(&1u16.to_le_bytes()); // planes
    dib.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&image_size.to_le_bytes());
    dib.extend_from_slice(&[0; 16]); // resolution and palette fields
    let row_bytes = image.width as usize * 4;
    for row in image.pixels.chunks_exact(row_bytes).rev() {
        for rgba in row.chunks_exact(4) {
            dib.extend_from_slice(&[rgba[2], rgba[1], rgba[0], 0]);
        }
    }
    Ok(dib)
}

struct ClipboardGuard;

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

struct GlobalMemory(HGLOBAL);

impl Drop for GlobalMemory {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { GlobalFree(self.0) };
        }
    }
}

fn publish_dib(dib: &[u8]) -> Result<(), PlatformError> {
    let window = unsafe { GetActiveWindow() };
    if window.is_null() {
        return Err(
            io::Error::other("Stirrup has no active window for clipboard ownership").into(),
        );
    }
    let mut memory = GlobalMemory(unsafe { GlobalAlloc(GMEM_MOVEABLE, dib.len()) });
    if memory.0.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    let destination = unsafe { GlobalLock(memory.0) };
    if destination.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(dib.as_ptr(), destination.cast::<u8>(), dib.len());
        GlobalUnlock(memory.0);
    }
    if unsafe { OpenClipboard(window) } == 0 {
        return Err(io::Error::last_os_error().into());
    }
    let _clipboard = ClipboardGuard;
    if unsafe { EmptyClipboard() } == 0 {
        return Err(io::Error::last_os_error().into());
    }
    if unsafe { SetClipboardData(CF_DIB as u32, memory.0) }.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    // SetClipboardData transfers ownership of HGLOBAL to Windows.
    memory.0 = null_mut();
    Ok(())
}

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

fn capture_virtual_desktop() -> Result<DesktopCapture, PlatformError> {
    let left = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
    let top = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
    let width = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
    let height = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };
    if width <= 0 || height <= 0 {
        return Err(PlatformError::InvalidImage);
    }
    let right = left.checked_add(width).ok_or(PlatformError::InvalidImage)?;
    let bottom = top.checked_add(height).ok_or(PlatformError::InvalidImage)?;
    let bounds = Rect {
        left,
        top,
        right,
        bottom,
    };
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
            left,
            top,
            SRCCOPY | CAPTUREBLT,
        )
    } == 0
    {
        return Err(io::Error::last_os_error().into());
    }

    let bgra = unsafe { std::slice::from_raw_parts(bits as *const u8, byte_count) };
    let image = RgbaImage::from_bgra(width as u32, height as u32, bgra)
        .ok_or(PlatformError::InvalidImage)?;
    Ok(DesktopCapture { bounds, image })
}

impl DesktopPlatform for WindowsPlatform {
    fn capture_desktop(&self) -> Result<DesktopCapture, PlatformError> {
        capture_virtual_desktop()
    }

    fn copy_image(&self, image: &RgbaImage) -> Result<(), PlatformError> {
        publish_dib(&encode_dib(image)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_virtual_desktop_into_valid_memory_image() {
        let capture = WindowsPlatform.capture_desktop().unwrap();
        assert!(capture.image.width > 0 && capture.image.height > 0);
        assert_eq!(
            capture.bounds.right - capture.bounds.left,
            capture.image.width as i32
        );
        assert_eq!(
            capture.bounds.bottom - capture.bounds.top,
            capture.image.height as i32
        );
        assert!(capture.image.is_valid());
    }

    #[test]
    fn encodes_bottom_up_dib_with_correct_channel_order() {
        let image = RgbaImage {
            width: 1,
            height: 2,
            pixels: vec![10, 20, 30, 255, 40, 50, 60, 255],
        };
        let dib = encode_dib(&image).unwrap();
        assert_eq!(dib.len(), 48);
        assert_eq!(i32::from_le_bytes(dib[4..8].try_into().unwrap()), 1);
        assert_eq!(i32::from_le_bytes(dib[8..12].try_into().unwrap()), 2);
        assert_eq!(&dib[40..], &[60, 50, 40, 0, 30, 20, 10, 0]);
    }

    #[test]
    fn rejects_invalid_dib_source() {
        assert!(
            encode_dib(&RgbaImage {
                width: 1,
                height: 1,
                pixels: vec![]
            })
            .is_err()
        );
    }
}
