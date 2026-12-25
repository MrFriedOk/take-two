pub struct Backend {
    tx: Sender<Event>,
    rx: Receiver<Command>,
}
