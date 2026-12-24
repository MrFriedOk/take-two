use eframe::Frame;
use egui::{CentralPanel, Ui};

pub struct TakeTwo {}

impl Default for TakeTwo {
    fn default() -> Self {
        Self {}
    }
}

impl eframe::App for TakeTwo {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| ui.heading("take-two"));
    }
}
