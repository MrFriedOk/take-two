use std::sync::mpsc::{Receiver, Sender, channel};

use crate::gui::{Command, Event};

pub struct Backend {
    tx: Sender<Event>,
    rx: Receiver<Command>,
}

impl Backend {
    pub fn new(tx: Sender<Event>, rx: Receiver<Command>) -> Self {
        Self { tx, rx }
    }
}
