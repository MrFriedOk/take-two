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
    pub fn from_pairs(pairs: Vec<String>) -> Option<Self> {
        let get = |key_ref: &str| {
            pairs
                .iter()
                .find(|key| key_ref == *key)
                .map(|value| value.as_str())
        };
        Some(Self {
            elapsed: get("elapsed").and_then(|str| str.parse().ok()),
            duration: get("duration").and_then(|str| str.parse().ok()),
            volume: Some(23),
            state: match get("state").expect("state") {
                "pause" => State::Pause,
                "play" => State::Play,
                "stop" => State::Stop,
                _ => return None,
            },
        })
    }
}
