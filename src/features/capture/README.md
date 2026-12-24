# Region capture

## Current behavior

F9 captures the primary monitor into a top-down, 32-bit GDI bitmap and converts its pixels from BGRA to an owned RGBA image in memory. Stirrup then shows a borderless, topmost fullscreen window with that snapshot darkened. The cursor becomes a crosshair. Dragging restores the selected area to full brightness and outlines it. Releasing prints the image-pixel rectangle and hides the overlay; Escape cancels. No screenshot or temporary image file is created. The snapshot is discarded in either case.

## Goal

Show a fluid dimmed selection surface with a crosshair. A mouse drag selects a region, mouse release commits, and Escape cancels.

## Plan

- Crop the untouched snapshot on release and hand it to the clipboard workflow. Do not encode or save an image file.
- Extend the capture surface to additional monitors, including mixed-DPI coordinate handling.
- Measure capture and texture upload latency on larger displays; move capture off the UI thread if it delays opening the overlay.

## Done when

The selected region copies to the clipboard with no tint or border, Escape preserves existing clipboard contents, and no on-disk capture is created. Full desktop support follows primary-monitor support.
