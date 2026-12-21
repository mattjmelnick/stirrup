# Region capture

## Goal

Show a fluid dimmed selection surface with a crosshair. A mouse drag selects a region, mouse release commits, and Escape cancels.

## Plan

- Capture a desktop snapshot into memory before the overlay is visible. For the Windows proof of concept, use a Win32 desktop bitmap capture path and convert it to tightly packed RGBA8 pixels.
- Create a borderless, topmost `egui` viewport over the target monitor. Make the cursor a crosshair and draw a translucent tint. During a drag, show the selected pixels at normal brightness and draw a crisp outline.
- Store selection coordinates in physical screen pixels. Convert from the viewport's logical coordinates at its boundary. Normalize drags in any direction; ignore a zero-area selection.
- Crop the untouched snapshot, close the overlay promptly, and hand the result to the clipboard workflow. Do not encode or save an image file.
- Redraw on pointer input rather than polling continuously. Keep expensive screen and pixel operations off the pointer event path.

## Done when

The overlay responds smoothly, captures only the requested region with no tint or border, handles Escape, and leaves no on-disk capture. After primary-monitor support, add virtual-desktop and mixed-DPI handling.
