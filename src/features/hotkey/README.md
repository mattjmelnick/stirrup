# Global shortcut

## Current behavior

Stirrup registers F9 with `MOD_NOREPEAT` on a dedicated Windows message thread. Each press wakes the hidden egui app and starts an in-memory virtual-desktop capture across all connected monitors. The overlay closes after a drag or Escape, and F9 can open it again. Ctrl+Q exits Stirrup from the overlay and unregisters the hotkey. Registration failure is returned at startup.

## Goal

Start region capture from anywhere on the Windows desktop without stealing focus until the selection overlay is ready.

## Plan

- Make the combination configurable and display registration conflicts in the UI.
- Route activation into the capture coordinator when the overlay is ready. Ignore repeat activations while capture is active.
- Keep OS message handling inside `platform/windows.rs`; the feature module decides what activation means.

## Done when

The shortcut opens capture reliably from another app, reports conflicts clearly, and stops working after Stirrup exits.
