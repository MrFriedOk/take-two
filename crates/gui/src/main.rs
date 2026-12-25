use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::{NativeOptions, run_native};
use egui_extras::install_image_loaders;

mod backend;
pub mod gui;

use gui::TakeTwo;

use crate::gui::{Command, Event};

fn main() -> eframe::Result {
    let options = NativeOptions {
        ..Default::default()
    };

    let (tx_c, rx_c) = channel::<Command>();
    let (tx_e, rx_e) = channel::<Event>();

    run_native(
        "take-two",
        options,
        Box::new(|context| {
            install_image_loaders(&context.egui_ctx);

            const APP: TakeTwo = TakeTwo{
               ..Default 
            }

            Ok(Box::<APP>::default())
        }),
    )
}
