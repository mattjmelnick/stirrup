# Clipboard delivery

**Status:** not implemented. Region selection currently discards its in-memory snapshot after printing the selected rectangle. This is the next feature to connect.

## Goal

Make the selected image pasteable into common Windows apps without creating a screenshot file.

## Plan

- Convert `RgbaImage` to a Windows image clipboard format, starting with `CF_DIBV5` for broad compatibility.
- Open the clipboard, clear prior contents only when a valid selection is ready, transfer ownership of the image memory to Windows, and close the clipboard on every path.
- Keep a failed copy visible to the user; never imply success when the clipboard is locked or format conversion fails.
- Use immediate clipboard data, not delayed rendering, so the image remains pasteable even after Stirrup exits.

## Done when

The image pastes into a common editor or document after the overlay closes and after Stirrup exits, and cancellation leaves existing clipboard contents intact.
