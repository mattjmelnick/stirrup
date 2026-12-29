# Clipboard delivery

**Status:** implemented for the Windows proof of concept (12/27/26), including selections across monitors in version 0.2.0. Releasing a nonempty drag crops the untouched in-memory snapshot and publishes a `CF_DIB` bitmap to the clipboard. Each successful capture replaces the prior clipboard contents. Escape, an empty drag, and Quit leave the clipboard alone.

## Goal

Make the selected image pasteable into common Windows apps without creating a screenshot file.

## Implementation

- Encode a 32-bit bottom-up `CF_DIB` in memory; no PNG, temporary image, or screenshot file is created.
- Allocate movable global memory and copy the DIB before opening or clearing the clipboard. Transfer ownership to Windows with `SetClipboardData`, then close the clipboard on every path.
- Show an error window if conversion, allocation, opening the clipboard, or transfer fails.
- Supply the pixels immediately so the image remains pasteable after Stirrup exits.

## Done when

The image pastes into a common editor or document after the overlay closes and after Stirrup exits, and cancellation leaves existing clipboard contents intact. Test with Paint or another image-aware app using Ctrl+V.
