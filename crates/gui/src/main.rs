use std::sync::{
    Arc,
    mpsc::{Receiver, Sender, channel},
};

use eframe::{NativeOptions, run_native};
use egui_extras::install_image_loaders;

mod backend;
pub mod gui;

use gui::TakeTwo;
use mpd::song::Track;

use crate::gui::{Command, Event};

fn main() -> eframe::Result {
    let options = NativeOptions {
        ..Default::default()
    };

    let (tx_c, rx_c) = channel::<Command>();
    let (tx_e, rx_e) = channel::<Event>();

    let destination: Vec<Track> = Vec::new();

    let tracks = Arc::new(destination);

    run_native(
        "take-two",
        options,
        Box::new(|context| {
            install_image_loaders(&context.egui_ctx);

            let app = TakeTwo {
                ..Default::default()
            };

            let boxed = Box::new(app);

            Ok(boxed)
        }),
    )
}
