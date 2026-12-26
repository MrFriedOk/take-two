use std::{
    ops::Deref,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::{Builder, spawn},
};

use eframe::{NativeOptions, run_native};
use egui_extras::install_image_loaders;

mod backend;
pub mod gui;

use gui::TakeTwo;
use mpd::{
    idle::{Idle, MIXER, OUTPUT, PLAYLIST},
    song::Track,
};

use crate::{
    backend::{Backend, IdleBackend},
    gui::{Command, Event},
};

#[tokio::main]
async fn init_idle(tx: Sender<Event>, addr: &str) {
    let subsystems = [MIXER, PLAYLIST, OUTPUT];

    let arg = subsystems.join(" ");

    let idle = IdleBackend::new(Idle::new(&arg), tx);

    idle.listen(addr).await.expect("you shouldn't break");
}

fn main() -> eframe::Result {
    static ADDR: &str = "127.0.0.1:6600";

    let options = NativeOptions {
        ..Default::default()
    };

    let (tx_c, rx_c) = channel::<Command>();
    let (tx_e, rx_e) = channel::<Event>();

    let destination: Vec<Track> = Vec::new();

    let mutex = Mutex::new(destination);

    let tracks = Arc::new(mutex);

    let idle_thread = Builder::new().name(String::from("idle"));

    let tx_idle_e = tx_e.clone();
    idle_thread
        .spawn(move || {
            init_idle(tx_idle_e, &ADDR);
        })
        .expect("no");

    let mut backend = Backend::new(Arc::clone(&tracks), tx_e, rx_c);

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

            let app = TakeTwo::new(tracks, tx_c, rx_e);

            let boxed = Box::new(app);

            Ok(boxed)
        }),
    )
}
