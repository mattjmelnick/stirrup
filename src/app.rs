use eframe::egui;

/// Temporary shell while the capture workflow is being implemented.
#[derive(Default)]
pub struct StirrupApp;

impl eframe::App for StirrupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Stirrup");
            ui.label("Windows screenshot utility — project skeleton");
            ui.separator();
            ui.label("Planned flow: shortcut → dimmed selection → image clipboard.");
            ui.label("The global shortcut, capture overlay, and clipboard are not wired yet.");
        });
    }
}
