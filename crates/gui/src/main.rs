use eframe::{NativeOptions, run_native};
use egui_extras::install_image_loaders;

pub mod gui;

use gui::TakeTwo;

fn main() -> eframe::Result {
    let options = NativeOptions {
        ..Default::default()
    };

    run_native(
        "take-two",
        options,
        Box::new(|context| {
            install_image_loaders(&context.egui_ctx);
            Ok(Box::<TakeTwo>::default())
        }),
    )
}
