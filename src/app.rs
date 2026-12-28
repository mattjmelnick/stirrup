use eframe::egui;

use crate::core::geometry::Rect;
use crate::core::image::RgbaImage;
use crate::core::selection::Selection;
use crate::features::capture::ViewMapping;
use crate::platform::DesktopPlatform;
use crate::platform::windows::{HotkeyService, WindowsPlatform};

enum CaptureState {
    Idle,
    Selecting {
        image: RgbaImage,
        texture: Option<egui::TextureHandle>,
        selection: Selection,
    },
    Error(String),
}

/// Stays hidden until F9 starts a capture.
pub struct StirrupApp {
    hotkey: HotkeyService,
    state: CaptureState,
    quitting: bool,
    startup_passes: u8,
}

impl StirrupApp {
    pub fn new(hotkey: HotkeyService) -> Self {
        Self {
            hotkey,
            state: CaptureState::Idle,
            quitting: false,
            startup_passes: 0,
        }
    }

    fn start_capture(&mut self, ctx: &egui::Context) {
        if matches!(self.state, CaptureState::Selecting { .. }) {
            return;
        }
        match WindowsPlatform.capture_desktop() {
            Ok(image) => {
                self.state = CaptureState::Selecting {
                    image,
                    texture: None,
                    selection: Selection::default(),
                };
                // The hidden startup window is parked offscreen. Move it to
                // the primary monitor before fullscreen chooses a monitor.
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(0.0, 0.0)));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            }
            Err(error) => {
                self.show_error(ctx, error.to_string());
            }
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn show_error(&mut self, ctx: &egui::Context, message: String) {
        self.state = CaptureState::Error(message);
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(560.0, 360.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
            100.0, 100.0,
        )));
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn hide_capture(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        // Hide synchronously before the now-empty frame can be presented.
        if let Some(window) = frame.winit_window() {
            window.set_visible(false);
        }
        self.state = CaptureState::Idle;
        // Keep the hidden window fullscreen. Restoring its tiny startup size
        // while visible caused a blank box to flash after selection.
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn paint_capture(
        ui: &mut egui::Ui,
        image: &RgbaImage,
        texture: &mut Option<egui::TextureHandle>,
        selection: &mut Selection,
    ) -> Option<Rect> {
        let ctx = ui.ctx().clone();
        let texture = texture.get_or_insert_with(|| {
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [image.width as usize, image.height as usize],
                &image.pixels,
            );
            ctx.load_texture(
                "desktop snapshot",
                color_image,
                egui::TextureOptions::LINEAR,
            )
        });

        let view = ui.max_rect();
        let mapping = ViewMapping {
            left: view.left(),
            top: view.top(),
            width: view.width(),
            height: view.height(),
            image_width: image.width,
            image_height: image.height,
        };
        let (pressed, down, released, position) = ctx.input(|input| {
            (
                input.pointer.button_pressed(egui::PointerButton::Primary),
                input.pointer.button_down(egui::PointerButton::Primary),
                input.pointer.button_released(egui::PointerButton::Primary),
                input.pointer.interact_pos(),
            )
        });
        if let Some(position) = position {
            let point = mapping.to_image(position.x, position.y);
            if pressed {
                selection.begin(point);
            } else if down || released {
                selection.update(point);
            }
        }

        ui.set_cursor_icon(egui::CursorIcon::Crosshair);
        let painter = ui.painter();
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        painter.image(texture.id(), view, uv, egui::Color32::from_gray(105));
        if let Some(preview) = selection.preview().filter(|rect| !rect.is_empty()) {
            let (left, top, right, bottom) = mapping.to_view(preview);
            let selected =
                egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom));
            painter
                .with_clip_rect(selected)
                .image(texture.id(), view, uv, egui::Color32::WHITE);
            painter.rect_stroke(
                selected,
                0.0,
                egui::Stroke::new(1.5, egui::Color32::WHITE),
                egui::StrokeKind::Inside,
            );
        }
        painter.text(
            view.min + egui::vec2(16.0, 16.0),
            egui::Align2::LEFT_TOP,
            "Drag to select  •  Esc cancels  •  Ctrl+Q quits",
            egui::FontId::proportional(16.0),
            egui::Color32::WHITE,
        );

        if released { selection.finish() } else { None }
    }
}

impl eframe::App for StirrupApp {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // eframe shows its root window after its first paint, even when the
        // initial viewport requested hidden. Hide it on the following pass.
        if self.startup_passes < 2 {
            self.startup_passes += 1;
            if self.startup_passes == 1 {
                ctx.request_repaint();
            } else if matches!(self.state, CaptureState::Idle) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
        }
        // `logic` also runs after a repaint request while the root window is hidden.
        if self.hotkey.take_activation() {
            self.start_capture(ctx);
        }
        if !self.quitting && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_capture(ctx, frame);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut done = false;
        let mut selected_image = None;
        match &mut self.state {
            CaptureState::Idle => {}
            CaptureState::Selecting {
                image,
                texture,
                selection,
            } => {
                if ctx.input(|input| input.modifiers.ctrl && input.key_pressed(egui::Key::Q)) {
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
                if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
                    selection.cancel();
                    done = true;
                } else {
                    egui::CentralPanel::no_frame().show(ui, |ui| {
                        if let Some(rect) = Self::paint_capture(ui, image, texture, selection) {
                            selected_image = Some(image.crop(rect));
                            done = true;
                        }
                    });
                }
            }
            CaptureState::Error(message) => {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.heading("Stirrup capture failed");
                    ui.label(message.as_str());
                    ui.label("Press F9 to try again.");
                    if ui.button("Dismiss").clicked() {
                        done = true;
                    }
                    if ui.button("Quit Stirrup").clicked() {
                        self.quitting = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            }
        }
        if done {
            let copy_result = selected_image.map(|image| {
                image
                    .ok_or(crate::platform::PlatformError::InvalidImage)
                    .and_then(|image| WindowsPlatform.copy_image(&image))
            });
            self.hide_capture(&ctx, frame);
            if let Some(Err(error)) = copy_result {
                self.show_error(&ctx, error.to_string());
            }
        }
    }
}
