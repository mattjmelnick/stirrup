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
            .with_inner_size([560.0, 360.0])
            .with_min_inner_size([420.0, 280.0])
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
