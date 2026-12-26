use std::{
    ops::Deref,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::spawn,
};

use eframe::{NativeOptions, run_native};
use egui_extras::install_image_loaders;

mod backend;
pub mod gui;

use gui::TakeTwo;
use mpd::{
    idle::{Idle, MIXER},
    song::Track,
};

use crate::{
    backend::{Backend, IdleBackend},
    gui::{Command, Event},
};

fn init_idles(tx: &Sender<Event>) {
    let subsystems = ["mixer", "playlist", "output"];
    let mut idle_backends: Vec<IdleBackend> = Vec::new();

    for subsystem in subsystems {
        let idle_backend = IdleBackend::new(Idle::new(subsystem), tx.clone());
        idle_backends.push(idle_backend);
    }
}

fn main() -> eframe::Result {
    let options = NativeOptions {
        ..Default::default()
    };

    let (tx_c, rx_c) = channel::<Command>();
    let (tx_e, rx_e) = channel::<Event>();

    let destination: Vec<Track> = Vec::new();

    let mutex = Mutex::new(destination);

    let tracks = Arc::new(mutex);

    init_idles(&tx_e);

    let mut backend = Backend::new(Arc::clone(&tracks), tx_e, rx_c);

    spawn(move || -> std::io::Result<()> {
        backend.init()?;
        Ok(())
    });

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
