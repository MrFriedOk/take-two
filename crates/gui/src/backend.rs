use std::sync::mpsc::{Receiver, Sender, channel};

use crate::gui::{Command, Event};

pub struct Backend {
    tx: Sender<Event>,
    rx: Receiver<Command>,
}

impl Backend {
    pub fn new() -> Self {
        let (tx, rx) = channel();

        Self { tx, rx }
    }
}
