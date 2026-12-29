# Region capture

## Current behavior

F9 captures the Windows virtual desktop, including monitors left or above the primary monitor, into a top-down, 32-bit GDI bitmap. Stirrup converts its pixels from BGRA to an owned RGBA image in memory, then positions a borderless, topmost window over the full virtual desktop. The frozen snapshot is darkened and the cursor becomes a crosshair. Dragging restores the selected area to full brightness and outlines it, even across monitor boundaries. Releasing a nonempty selection copies the cropped image to the clipboard and hides the overlay; Escape cancels without changing the clipboard. No screenshot or temporary image file is created.

## Goal

Show a fluid dimmed selection surface with a crosshair. A mouse drag selects a region, mouse release commits, and Escape cancels.

## Plan

- Keep capture bounds and window placement in physical virtual-desktop coordinates. Map egui pointer positions into image-local pixels, independent of monitor origin and scale.
- Split the frozen image into tiles within the GPU texture size limit so wide virtual desktops can render.
- Measure capture and texture upload latency on larger displays; move capture off the UI thread if it delays opening the overlay.

Capture memory scales with the virtual desktop's bounding rectangle, including any gaps between displays. The snapshot and its overlay textures are released when selection ends.

## Done when

The selected region copies to the clipboard with no tint or border, Escape preserves existing clipboard contents, and no on-disk capture is created. A live two-monitor check covered a virtual desktop beginning at a negative X coordinate and verified the size and pixels of a cross-monitor clipboard image.
