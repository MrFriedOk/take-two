use std::fmt::{Display, Formatter};

use serde::Serialize;
use serde_json::{json, to_string, to_string_pretty};

pub const MAX_VOL: u8 = 100;

#[derive(Serialize, PartialEq)]
pub enum State {
    Stop,
    Play,
    Pause,
}

#[derive(Serialize)]
pub struct Status {
    pub elapsed: Option<f32>,
    pub duration: Option<f32>,
    pub volume: Option<u8>,
    pub state: State,
}

impl Display for State {
    fn fmt(&self, formatter: &mut Formatter) -> Result<(), std::fmt::Error> {
        let mut write = |value: &str| writeln!(formatter, "sate: {value}");
        match self {
            Self::Stop => write("stop"),
            Self::Play => write("play"),
            Self::Pause => write("pause"),
        };

        Ok(())
    }
}

impl Status {
    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Option<Self> {
        let get = |key_ref: &str| {
            pairs
                .iter()
                .find(|(key, _)| *key == key_ref)
                .map(|(_, value)| value.as_str())
        };
        Some(Self {
            elapsed: get("elapsed").and_then(|str| str.parse().ok()),
            duration: get("duration").and_then(|str| str.parse().ok()),
            volume: get("volume")
                .filter(|str| *str != "-1")
                .and_then(|str| str.parse().ok()),
            state: match get("state")? {
                "pause" => State::Pause,
                "play" => State::Play,
                "stop" => State::Stop,
                _ => return None,
            },
        })
    }

    pub fn json(&self) -> Result<String, serde_json::Error> {
        let pretty = json!(&self);

        to_string(&pretty)
    }
}
