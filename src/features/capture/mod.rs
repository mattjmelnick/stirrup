//! Capture coordinator and selection overlay belong here.
//!
//! Sequence: capture desktop in memory, show overlay, select physical-pixel rect,
//! crop the snapshot, then pass the image to `clipboard`.
