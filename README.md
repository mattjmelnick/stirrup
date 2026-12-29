# Stirrup

Stirrup is a Windows-first screenshot utility written in Rust. The initial goal is a fast keyboard-driven capture: press a global shortcut, drag a region on a dimmed desktop, and paste the result from the clipboard. Captures stay in memory and are never saved to a file by the capture workflow.

**Status:** multi-monitor region capture is implemented in version 0.2.0 (12/28/26). F9 now freezes the full Windows virtual desktop, including monitors with negative coordinates. A drag can cross monitor boundaries and copies the selected pixels to the clipboard.

**Status:** the portable release build uses the Windows GUI subsystem (12/27/26). Double-clicking its `.exe` starts Stirrup without a console window. Startup errors appear in a dialog.

**Status:** Windows primary-monitor screenshot proof of concept is complete (12/27/26). Press F9, drag a nonempty region, release, then paste the image with Ctrl+V. Each successful capture replaces the clipboard image. Escape cancels without changing the clipboard. No screenshot or temporary image file is written by Stirrup.

**Status:** primary-monitor region selection is implemented (12/23/26). `cargo run` starts hidden. Press F9 to freeze and darken the primary monitor, drag a region, and release to close the overlay. Escape cancels; Ctrl+Q exits Stirrup. The selected rectangle is printed to stderr for this development milestone. Clipboard transfer is the next step, so no screenshot is saved or copied yet.

**Status**: first hotkey step implemented (12/21/26). cargo run starts with its window hidden. Press F9 to show a Hello window; close that window to hide it, or use its Quit button to exit. The dimmed capture overlay, screen capture, and clipboard transfer are not implemented yet.

**Status**: project skeleton (12/20/26). cargo run opens a small framework shell. The global shortcut, overlay, screen capture, and clipboard transfer are planned but not implemented yet.

## Stack

- [`eframe` / `egui`](https://docs.rs/eframe/latest/eframe/) provides native windows, immediate-mode input, and 2D painting for the selection overlay and future viewer. It uses the `glow` renderer here; `wgpu` is excluded to keep the initial build smaller.
- [`windows-sys`](https://docs.rs/windows-sys/latest/windows_sys/) supplies thin Win32 bindings for the global shortcut, pixel capture, and clipboard. It is a Windows-only dependency.
- The `core` module owns physical-pixel geometry and RGBA image data without UI or operating-system types. A `DesktopPlatform` adapter contains OS-specific operations so another platform can be added later.

The app is event-driven and requests redraws on input or state changes. It captures pixels before showing the overlay, so the tint and border cannot enter the image. The current GDI capture runs once when F9 is pressed; move it to a worker only if measured capture time makes the UI feel slow. The captured image remains in memory until release or cancellation; a completed selection is cropped and copied to the clipboard before it is discarded. The overlay uses tiled textures so a wide virtual desktop does not exceed the GPU's texture size limit.

## Layout

```text
src/
  main.rs                 Native entry point
  app.rs                  Hidden app, selection overlay, and hotkey routing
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

1. Register F9 with `RegisterHotKey` and receive `WM_HOTKEY`.
2. Capture the full Windows virtual desktop into an in-memory `RgbaImage` before showing the overlay.
3. Position a borderless, topmost overlay over the virtual desktop. Draw the frozen snapshot dimmed, with the selected rectangle at full brightness and a crosshair cursor.
4. On mouse release, normalize the drag in physical image pixels, crop the untouched snapshot, and publish a `CF_DIB` bitmap to the Windows clipboard. Hide the overlay after transfer. Escape cancels without changing the clipboard.
5. Press F9 again to replace the clipboard image with another selection. Paste into an image-aware app with Ctrl+V; Stirrup creates no screenshot file.

The view is a frozen snapshot while selecting, which keeps the selection and captured pixels aligned across monitors. The virtual desktop's bounding rectangle can include empty space between monitors; that space is included if the selected region crosses it.

The hidden host window starts offscreen because `eframe` briefly displays its first rendered frame. F9 moves and sizes it to the virtual desktop before showing the overlay; completing or canceling a selection hides it before an empty frame can appear.

## Build

On Windows with a current Rust toolchain:

```powershell
cargo run
```

For a distributable x64 executable, build from a Visual Studio Developer PowerShell:

```powershell
cargo build --release
```

The executable is `target\release\stirrup.exe` with the default Cargo target directory. Release builds use the Windows GUI subsystem, so launching the `.exe` directly does not open a console window. Debug builds keep console output for development. The destination computer does not need Rust, but may need the [x64 Visual C++ Redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/).

If F9 is already registered by another app, startup returns a Windows error. See [capture](src/features/capture/README.md), [hotkey](src/features/hotkey/README.md), [clipboard](src/features/clipboard/README.md), and [viewer](src/features/viewer/README.md) for details and remaining work.
