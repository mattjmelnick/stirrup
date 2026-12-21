mod app;
mod core;
mod features;
mod platform;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([560.0, 360.0])
            .with_min_inner_size([420.0, 280.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Stirrup",
        options,
        Box::new(|_| Ok(Box::<app::StirrupApp>::default())),
    )
}
