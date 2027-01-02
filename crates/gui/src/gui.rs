use std::{
    fmt::Formatter,
    path::Path,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
};

use eframe::Frame;
use egui::{
    CentralPanel, Color32, Context, Image, ImageSource, Panel, Popup, ScrollArea, Slider,
    TextStyle, Ui, Visuals, include_image,
};
use mpd::{
    io::{Command, Event, IdleEvent},
    mpd::Mpd,
    playlist::StoredPlaylist,
    song::{Song, Track},
    status::{MAX_VOL, State, Status},
    stream::Stream,
};
use rpc::client::{Activity, RpcStats};

use crate::Library;

#[derive(Default)]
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

#[derive(Default)]
pub struct Style {
    dark: bool,
    panel: Rgb,
}

struct Volume {
    current: Option<u8>,
    previous: Option<u8>,
}

impl std::fmt::Display for Volume {
    fn fmt(&self, formatter: &mut Formatter) -> Result<(), std::fmt::Error> {
        let mut write = |key: &str, value: &str| writeln!(formatter, "{key}: {value}");

        let current = match self.current {
            Some(volume) => &*volume.to_string(),
            None => "none",
        };
        let previous = match self.previous {
            Some(volume) => &*volume.to_string(),
            None => "none",
        };

        write("current", current)?;
        write("previous", previous)
    }
}

struct Stats {
    volume: Volume,
    state: State,
    now_playing: Option<Song>,
    duration: Option<f32>,
    position: Option<f32>,
}

impl Volume {
    fn update(&mut self, current: Option<u8>) {
        self.previous = self.current;
    }

    fn empty() -> Self {
        Self {
            current: None,
            previous: None,
        }
    }
}

impl Stats {
    fn new(tx: &Sender<Command>, rx: &Receiver<Event>) -> Self {
        let status = match tx.send(Command::Status) {
            Ok(()) => match rx.recv() {
                Ok(event) => match event {
                    Event::Status(status) => Some(status),
                    _ => None,
                },
                Err(_) => None,
            },
            Err(_) => None,
        };
        let Some(status) = status else {
            return Self::empty();
        };

        let volume = Volume {
            current: status.volume,
            previous: None,
        };

        let now_playing = match tx.send(Command::CurrentSong) {
            Ok(_) => match rx.recv() {
                Ok(event) => match event {
                    Event::CurrentSong(song) => Some(song),
                    _ => None,
                },
                Err(error) => {
                    eprintln!("{error}");
                    None
                }
            },
            Err(error) => {
                eprintln!("{error}");
                None
            }
        };

        Self {
            volume,
            state: status.state,
            now_playing,
            duration: status.duration,
            position: status.elapsed,
        }
    }

    fn empty() -> Self {
        Self {
            volume: Volume::empty(),
            state: State::Stop,
            now_playing: None,
            duration: None,
            position: None,
        }
    }

    fn update_all(&mut self, status: Status) {
        self.state = status.state;
        self.volume.update(status.volume);
        self.duration = status.duration;
        self.position = status.elapsed;
    }
}

pub struct TakeTwo<'a> {
    style: Style,
    tx: Sender<Command<'a>>,
    rx: Receiver<Event>,
    screen: Screen,
    library: Library,
    stats: Stats,
    rpc_stats: Option<RpcStats>,
}

fn build_activity(stats: &Stats) -> Activity {
    let unbox = |boxed: &Option<Box<str>>| -> Option<String> {
        boxed.clone().map(|boxed| String::from(boxed))
    };
    Activity {
        song: stats
            .now_playing
            .as_ref()
            .and_then(|song| unbox(&song.title)),
        album: stats
            .now_playing
            .as_ref()
            .and_then(|song| unbox(&song.album)),
        artist: stats
            .now_playing
            .as_ref()
            .and_then(|song| unbox(&song.artist)),
    }
}

impl<'a> TakeTwo<'a> {
    pub fn new(library: Library, tx: Sender<Command<'a>>, rx: Receiver<Event>) -> Self {
        let style = Style {
            dark: true,
            panel: Rgb(10, 10, 10),
        };
        let stats = Stats::new(&tx, &rx);

        let activity = build_activity(&stats);

        let rpc_stats = RpcStats::new(Some(activity)).ok();

        Self {
            tx,
            rx,
            screen: Screen::Home,
            library,
            style,
            stats,
            rpc_stats,
        }
    }

    fn update_rpc(&mut self) {
        if let Some(stats) = self.rpc_stats.as_mut() {
            let activity = build_activity(&self.stats);
            stats.update(activity);
        };
    }

    fn style(&self, context: &Context) {
        context.set_visuals(Visuals {
            dark_mode: self.style.dark,
            panel_fill: Color32::from_rgb(
                self.style.panel.0,
                self.style.panel.1,
                self.style.panel.2,
            ),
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
        //println!("{:?}", self.tx);
        loop {
            match self.rx.try_recv() {
                Ok(event) => match event {
                    Event::Status(status) => {
                        //println!("{}", status.json()?);
                        self.stats.update_all(status);
                    }
                    Event::Idle(idle_event) => match idle_event {
                        IdleEvent::Mixer => println!("volume popup"),
                        IdleEvent::Output => println!("idk what this is"),
                        IdleEvent::Playlist => println!("playlist popup"),
                        IdleEvent::Player => {
                            self.tx.send(Command::CurrentSong);
                            self.update_rpc();
                            println!("song updated")
                        }
                        _ => (),
                    },
                    Event::Image(picture) => println!("give image to track"),
                    Event::Add(id) => {
                        println!("add song to position")
                    }
                    Event::Search(track) => println!("update search results?"),
                    Event::State => {
                        self.tx.send(Command::Status);
                        println!("ask for status")
                    }
                    Event::Error(error) => println!("let user know an error happened"),
                    Event::CurrentSong(song) => {
                        println!("{song:?}");
                        self.stats.now_playing = Some(song);
                    }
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
                if let Some(volume) = self.stats.volume.current.as_mut() {
                    let response = ui.add(Slider::new(volume, 0..=MAX_VOL).text("vol"));

                    if response.changed() {
                        let _result = self.tx.send(Command::Volume(*volume));
                    };
                };
                match self.stats.state {
                    State::Pause => {
                        if ui.button("play").clicked() {
                            self.tx.send(Command::Toggle);
                        }
                    }
                    State::Stop => {
                        if ui.button("play").clicked() {
                            self.tx.send(Command::Play(None));
                        }
                    }
                    State::Play => {
                        if ui.button("pause").clicked() {
                            self.tx.send(Command::Toggle);
                        }
                    }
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
