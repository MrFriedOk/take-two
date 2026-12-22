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
    volume: Option<u32>,
    state: State,
}

impl Status {
    pub fn from_pairs(pairs: Vec<String>) -> Self {
        let get = |key: &str| {
            pairs
                .iter()
                .find(|key| key == key)
                .map(|value| value.as_str())
        };
        Self {
            elapsed: get("elapsed").and_then(|str| str.parse().ok()),
            duration: get("duration"),
            volume: Some(23),
            state: State::Pause,
        }
    }
}
