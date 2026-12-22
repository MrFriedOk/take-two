#[derive(Debug)]
pub enum State {
    Stop,
    Play,
    Pause,
}

#[derive(Debug)]
pub struct Status {
    state: State,
}

impl Status {
    pub fn from_pairs(pairs: Vec<String>) -> Self {
        Self {
            state: State::Pause,
        }
    }
}
