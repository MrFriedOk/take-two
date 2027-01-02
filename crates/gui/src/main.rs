use std::{
    ops::Deref,
    path::Path,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::{Builder, spawn},
};

use eframe::{NativeOptions, run_native};
use egui::{IconData, ViewportBuilder};
use egui_extras::install_image_loaders;

mod backend;
mod gui;

use gui::TakeTwo;
use mpd::{
    idle::{Idle, MIXER, OPTIONS, OUTPUT, PLAYER, PLAYLIST},
    io::{Command, Event},
    playlist::StoredPlaylist,
    song::Track,
};

use crate::backend::{Backend, IdleBackend};

pub struct Library {
    pub tracks: Arc<Mutex<Vec<Track>>>,
    pub stored_playlists: Arc<Mutex<Vec<StoredPlaylist>>>,
}

impl Library {
    pub fn new() -> Self {
        Self {
            tracks: Arc::new(Mutex::new(Vec::new())),
            stored_playlists: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

#[tokio::main]
async fn init_idle(tx: Sender<Event>, addr: &str) {
    let subsystems = [MIXER, PLAYLIST, OUTPUT, PLAYER, OPTIONS];

    let arg = subsystems.join(" ");

    let idle = IdleBackend::new(&arg, tx);

    idle.listen(addr).await.expect("you shouldn't break");
}

fn get_icon(icon: Arc<IconData>) {
    let path = Path::new("../assets/icon.png");

    match std::fs::read(path) {
        Err(error) => {
            eprintln!("couldn't get icon: {error}");
        }
        Ok(bytes) => println!("{bytes:?}"),
    };
}

fn main() -> eframe::Result {
    static ADDR: &str = "127.0.0.1:6600";

    let icon = Arc::new(IconData::default());
    let icon_cloned = Arc::clone(&icon);

    let icon_thread = Builder::new().name(String::from("icon-builder"));

    icon_thread.spawn(move || get_icon(icon_cloned));

    let viewport = ViewportBuilder {
        title: Some(String::from("take-two")),
        app_id: Some(String::from("take-two")),
        icon: Some(icon),
        ..Default::default()
    };

    let options = NativeOptions {
        viewport,
        ..Default::default()
    };

    let (tx_c, rx_c) = channel::<Command>();
    let (tx_e, rx_e) = channel::<Event>();

    let destination: Vec<Track> = Vec::new();

    let mutex = Mutex::new(destination);

    let library = Library::new();

    let idle_thread = Builder::new().name(String::from("idle"));

    let tx_idle_e = tx_e.clone();
    idle_thread
        .spawn(move || {
            init_idle(tx_idle_e, &ADDR);
        })
        .expect("no");

    let mut backend = Backend::new(Arc::clone(&library.tracks), tx_e, rx_c);

    let backend_thread = Builder::new().name(String::from("backend"));

    backend_thread
        .spawn(move || -> std::io::Result<()> {
            backend.init(&ADDR)?;
            Ok(())
        })
        .expect("you better fwweaking spawn this thread");

    run_native(
        "take-two",
        options,
        Box::new(|context| {
            install_image_loaders(&context.egui_ctx);

            let app = TakeTwo::new(library, tx_c, rx_e);

            let boxed = Box::new(app);

            Ok(boxed)
        }),
    )
}
