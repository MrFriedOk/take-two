use eframe::Frame;
use egui::{CentralPanel, Color32, Context, Ui, Visuals};

struct Rgb(u8, u8, u8);

impl Rgb {
    fn split(&self) -> (u8, u8, u8) {
        (self.0, self.1, self.2)
    }
}

pub struct TakeTwo {
    dark: bool,
    panel: Rgb,
}

impl Default for TakeTwo {
    fn default() -> Self {
        Self {
            dark: false,
            panel: Rgb(10, 10, 10),
        }
    }
}

impl TakeTwo {
    fn style(&self, context: &Context) {
        context.set_visuals(Visuals {
            dark_mode: self.dark,
            panel_fill: Color32::from_rgb(),
            ..Default::default()
        });
    }
}

impl eframe::App for TakeTwo {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.style(ui.ctx());
        CentralPanel::default().show(ui, |ui| ui.heading("take-two"));
    }
}
