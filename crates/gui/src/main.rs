use eframe::{NativeOptions, run_native};
use egui_extras::install_image_loaders;

fn main() {
    let options = NativeOptions {
        ..Default::default()
    };

    run_native(
        "take-two",
        options,
        Box::new(|context| install_image_loaders(&context.egui_ctx); Ok(Box::Setup::default())),
    )
}
