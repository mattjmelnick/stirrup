# Global shortcut

## Goal

Start region capture from anywhere on the Windows desktop without stealing focus until the selection overlay is ready.

## Plan

- Register a user-configurable combination with the Windows `RegisterHotKey` API. Choose a default that avoids the Windows screenshot shortcuts; handle registration failure visibly because another app may own the combination.
- Route `WM_HOTKEY` from a Windows message loop into application state. Ignore repeat activations while a capture is active.
- Unregister on shutdown. Keep OS message handling inside `platform/windows.rs`; the feature module decides what activation means.

## Done when

The shortcut opens capture reliably from another app, reports conflicts, and stops working after Stirrup exits.
