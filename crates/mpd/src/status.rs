#[derive(Debug)]
pub enum State {
    Stop,
    Play,
    Pause,
}

#[derive(Debug)]
pub struct Status {
    elapsed: Option<f32>,
    duration: Option<f32>,
    volume: Option<u32>
    state: State,
}

impl Status {
    pub fn from_pairs(pairs: Vec<String>) -> Self {
        Self {
            state: State::Pause,
        }
    }

}
