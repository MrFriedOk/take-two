use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, Sender, channel},
};

use eframe::Frame;
use egui::{CentralPanel, Color32, Context, ScrollArea, TextStyle, Ui, Visuals};
use mpd::{
    mpd::Mpd,
    song::{Song, Track},
    status::Status,
    stream::Stream,
};

struct Rgb(u8, u8, u8);

impl Rgb {
    fn split(&self) -> (u8, u8, u8) {
        (self.0, self.1, self.2)
    }
}

pub struct TakeTwo {
    dark: bool,
    panel: Rgb,
    status: Option<Status>,
    tracks: Arc<Mutex<Vec<Track>>>,
    tx: Sender<Command>,
    rx: Receiver<Event>,
}

pub enum Event {
    Status(Status),
}

pub enum Command {
    Status,
}

impl TakeTwo {
    pub fn new(tracks: Arc<Mutex<Vec<Track>>>, tx: Sender<Command>, rx: Receiver<Event>) -> Self {
        Self {
            dark: true,
            status: None,
            panel: Rgb(10, 10, 10),
            tracks,
            tx,
            rx,
        }
    }
    fn style(&self, context: &Context) {
        context.set_visuals(Visuals {
            dark_mode: self.dark,
            panel_fill: Color32::from_rgb(self.panel.0, self.panel.1, self.panel.2),
            ..Default::default()
        });
    }

    fn carousel(&mut self, ui: &mut Ui) {
        let height = ui.text_style_height(&TextStyle::Body);

        ScrollArea::horizontal().show_rows(ui, height, 5, |ui, range| todo!());
    }

    fn list(&mut self, ui: &mut Ui) {
        let height = ui.text_style_height(&TextStyle::Body);
        ScrollArea::vertical().show_rows(ui, height, 5, |ui, range| todo!());
    }

    fn update(&mut self) {
        let stuff = self
            .tracks
            .lock()
            .expect("lock Mutex")
            .iter()
            .map(|track| track.json().expect("serialize"))
            .collect::<Vec<String>>();
        println!("{:?}", stuff);
    }
}

impl eframe::App for TakeTwo {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.update();
        self.style(ui.ctx());
        CentralPanel::default().show(ui, |ui| {
            ui.heading("take-two");
        });
    }
}
