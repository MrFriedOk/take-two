use eframe::Frame;
use egui::{CentralPanel, Context, Ui, Visuals};

pub struct TakeTwo {}

impl Default for TakeTwo {
    fn default() -> Self {
        Self {}
    }
}

impl TakeTwo {
    fn style(&self, context: &Context) {
        context.set_visuals(Visuals::dark());
    }
}

impl eframe::App for TakeTwo {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.style(ui.ctx());
        CentralPanel::default().show(ui, |ui| ui.heading("take-two"));
    }
}
