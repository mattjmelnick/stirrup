use eframe::egui;

use crate::platform::windows::HotkeyService;

/// Hidden until F9 is pressed. The capture overlay will replace this window later.
pub struct StirrupApp {
    hotkey: HotkeyService,
    quitting: bool,
}

impl StirrupApp {
    pub fn new(hotkey: HotkeyService) -> Self {
        Self {
            hotkey,
            quitting: false,
        }
    }
}

impl eframe::App for StirrupApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // `logic` still runs after request_repaint when the root window is hidden.
        if self.hotkey.take_activation() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        if !self.quitting && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Hello from Stirrup!");
            ui.label("F9 opened this window. Screenshot selection comes next.");
            ui.label("Close this window to hide it, then press F9 to reopen it.");
            if ui.button("Quit Stirrup").clicked() {
                self.quitting = true;
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}
