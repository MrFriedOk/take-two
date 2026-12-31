use std::{
    path::Path,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
};

use eframe::Frame;
use egui::{
    CentralPanel, Color32, Context, Image, ImageSource, Panel, Popup, ScrollArea, TextStyle, Ui,
    Visuals, include_image,
};
use mpd::{
    mpd::{Command, Event, IdleEvent, Mpd},
    playlist::StoredPlaylist,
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

#[derive(PartialEq)]
pub enum Screen {
    Home,
    Queue,
    Playlists,
    Search,
}

pub struct Library {
    tracks: Arc<Mutex<Vec<Track>>>,
    stored_playlists: Arc<Mutex<Vec<StoredPlaylist>>>,
}

impl Library {
    pub fn new() -> Self {
        Self {
            tracks: Arc::new(Mutex::new(Vec::new())),
            stored_playlists: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

pub struct TakeTwo<'a> {
    dark: bool,
    panel: Rgb,
    status: Option<Status>,
    tx: Sender<Command<'a>>,
    rx: Receiver<Event>,
    screen: Screen,
    library: Library,
}

impl<'a> TakeTwo<'a> {
    pub fn new(tx: Sender<Command<'a>>, rx: Receiver<Event>) -> Self {
        Self {
            dark: true,
            status: None,
            panel: Rgb(10, 10, 10),
            tx,
            rx,
            screen: Screen::Home,
            library: Library::new(),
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
        let guard = self.library.tracks.lock().expect("lock mutex");
        ScrollArea::vertical()
            .id_salt("songs_list_basic")
            .show_rows(ui, height, guard.len(), |ui, range| {
                for track in guard.iter() {
                    ui.push_id(track.file.clone(), |ui| {
                        ui.vertical(|ui| {
                            //let option = track.image(&self.tx, &self.rx);
                            //let source = match option {
                            //    Some(picture) => {
                            //        let picture = picture;
                            //        let uri = picture.uri();
                            //        Image::from_uri(uri).source(ui)
                            //    }
                            //    None => include_image!("../assets/placeholder.png"),
                            //};

                            //ui.image(source);
                            ui.horizontal(|ui| {
                                ui.label(&track.file);
                            });
                            //println!("image would be here, enjoy this spam instead");
                        })
                    });
                }
            });
    }

    fn update(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        loop {
            match self.rx.try_recv() {
                Ok(event) => match event {
                    Event::Status(status) => {
                        println!("{}", status.json()?);
                        self.status = Some(status);
                    }
                    Event::Idle(idle_event) => match idle_event {
                        IdleEvent::Mixer => println!("volume popup"),
                        IdleEvent::Output => println!("idk what this is"),
                        IdleEvent::Playlist => println!("playlist popup"),
                    },
                    Event::Image(picture) => println!("give image to track"),
                    Event::Add(id) => {
                        println!("add song to position")
                    }
                    Event::Search(track) => println!("update search results?"),
                },
                Err(error) => match error {
                    TryRecvError::Empty => break,
                    TryRecvError::Disconnected => {
                        return Err(Box::new(std::io::Error::other("disconnected")));
                    }
                },
            }
        }
        Ok(())
    }

    fn playback(&mut self, ui: &mut Ui) {
        Panel::bottom("playback").exact_size(75.).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("play").clicked() {
                    self.tx.send(Command::Play(None));
                }
            })
        });
    }

    fn home_screen(&mut self, ui: &mut Ui) {
        self.list(ui);
    }

    fn queue_screen(&mut self, ui: &mut Ui) {}

    fn playlists_screen(&mut self, ui: &mut Ui) {
        let stored = self.library.stored_playlists.lock().expect("lock mutex");

        if self.library.stored_playlists.is_poisoned() {
            ui.label("error");
            return;
        };

        if stored.is_empty() {
            match self.tx.send(Command::GetPlaylists {
                list: Arc::clone(&self.library.stored_playlists),
            }) {
                Ok(()) => (),
                Err(error) => eprintln!("{error}"),
            };
            ui.label("loading");
        };
    }

    fn search_screen(&mut self, ui: &mut Ui) {}

    fn navigation(&mut self, ui: &mut Ui) {
        Panel::left("navigation").show(ui, |ui| {
            ui.selectable_value(&mut self.screen, Screen::Home, "home");
            ui.selectable_value(&mut self.screen, Screen::Queue, "queue");
            ui.selectable_value(&mut self.screen, Screen::Playlists, "playlists");
            ui.selectable_value(&mut self.screen, Screen::Search, "search");
        });
    }
}

impl<'a> eframe::App for TakeTwo<'a> {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.update().expect("update hopefully");
        self.style(ui.ctx());

        self.playback(ui);

        self.navigation(ui);

        CentralPanel::default().show(ui, |ui| {
            //ui.heading("take-two");
            match self.screen {
                Screen::Home => self.home_screen(ui),
                Screen::Queue => self.queue_screen(ui),
                Screen::Playlists => self.playlists_screen(ui),
                Screen::Search => self.search_screen(ui),
            }
        });

        //Popup::new("popup", ui, anchor, )
    }
}
