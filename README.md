# Stirrup

Stirrup is a Windows-first screenshot utility written in Rust. The initial goal is a fast keyboard-driven capture: press a global shortcut, drag a region on a dimmed desktop, and paste the result from the clipboard. Captures stay in memory and are never saved to a file by the capture workflow.

**Status:** first hotkey step implemented (12/21/26). `cargo run` starts with its window hidden. Press F9 to show a Hello window; close that window to hide it, or use its Quit button to exit. The dimmed capture overlay, screen capture, and clipboard transfer are not implemented yet.
=======
**Status:** project skeleton (12/20/26). `cargo run` opens a small framework shell. The global shortcut, overlay, screen capture, and clipboard transfer are planned but not implemented yet.

## Stack

- [`eframe` / `egui`](https://docs.rs/eframe/latest/eframe/) provides native windows, immediate-mode input, and 2D painting for the selection overlay and future viewer. It uses the `glow` renderer here; `wgpu` is excluded to keep the initial build smaller.
- [`windows-sys`](https://docs.rs/windows-sys/latest/windows_sys/) supplies thin Win32 bindings for the global shortcut, pixel capture, and clipboard. It is a Windows-only dependency.
- The `core` module owns physical-pixel geometry and RGBA image data without UI or operating-system types. A `DesktopPlatform` adapter contains OS-specific operations so another platform can be added later.

The app should remain event-driven and request redraws only on input or state changes. Screen capture and clipboard format conversion should run away from the UI event loop when they could pause rendering. The overlay should appear only after the desktop pixels have been captured, so its tint and border do not enter the image.

## Layout

```text
src/
  main.rs                 Native entry point
  app.rs                  Hidden Hello window and hotkey event routing
  core/                   OS-independent geometry, pixels, selection state
  platform/               DesktopPlatform contract and Windows adapter
  features/
    hotkey/               Global shortcut and activation
    capture/              Desktop snapshot and drag overlay
    clipboard/            Image clipboard delivery
    viewer/               Future viewer and text/shape annotations
```

Each feature directory has its own README with scope and implementation notes.

## Intended capture sequence

1. Register F9 with `RegisterHotKey` and receive `WM_HOTKEY`. Make the shortcut configurable later.
2. Capture desktop pixels into `RgbaImage` before showing the overlay.
3. Show a borderless, topmost overlay with a dark tint and crosshair cursor. Draw the selected rectangle at full brightness from the captured image.
4. On mouse release, normalize and crop the rectangle in physical-pixel coordinates.
5. Put the cropped pixels on the Windows clipboard as an image, close the overlay, and stay ready for the next shortcut. Escape cancels without changing the clipboard.

The first milestone can target the primary monitor. Multi-monitor coordinates and mixed DPI should be handled before claiming full desktop support.

## Build

On Windows with a current Rust toolchain:

```powershell
cargo run
```

If F9 is already registered by another app, startup returns a Windows error. See [capture](src/features/capture/README.md), [hotkey](src/features/hotkey/README.md), [clipboard](src/features/clipboard/README.md), and [viewer](src/features/viewer/README.md) for the work ahead.
