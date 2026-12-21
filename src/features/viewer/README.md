# Image viewer and annotations

## Goal

Later, preview a captured image and add editable text and basic shapes before copying it.

## Plan

- Reuse `egui` for the image canvas, toolbar, text input, shape handles, and keyboard commands. Keep the underlying screenshot as immutable RGBA pixels.
- Represent text and shapes as separate objects with positions, style, and draw order. Paint them as a preview; composite into a new image only when the user copies the result.
- Add rectangle, ellipse, arrow, and text tools incrementally. Preserve precise image-to-view coordinate mapping during zoom and pan.
- Keep viewer state independent of Windows clipboard and capture APIs so future OS adapters can reuse it.

## Done when

A user can open a fresh capture, add and adjust text or shapes, and copy the composited image without writing a file.
