#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(windows)]
mod app;
mod core;
mod features;
mod platform;

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = eframe::egui::Context::default();
    let hotkey = platform::windows::HotkeyService::start(ctx.clone())?;

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: eframe::egui::ViewportBuilder::default()
            // eframe briefly shows the first painted frame before honoring a
            // hidden viewport. Keep that frame outside the desktop.
            .with_inner_size([1.0, 1.0])
            .with_position([-32_000.0, -32_000.0])
            .with_decorations(false)
            .with_window_level(eframe::egui::WindowLevel::AlwaysOnTop)
            .with_visible(false),
        ..Default::default()
    };

    eframe::run_native_ext(
        "Stirrup",
        options,
        Some(ctx),
        Box::new(move |_| Ok(Box::new(app::StirrupApp::new(hotkey)))),
    )?;
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Stirrup's proof of concept currently runs on Windows only.");
}
