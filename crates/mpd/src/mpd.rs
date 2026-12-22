use std::error::Error;
use std::io::StdoutLock;
use std::num::ParseIntError;

use crate::status::{State, Status};
use crate::stream::Stream;

pub const ACK: &str = "ACK";
pub const OK: &str = "OK";

pub enum StatusError {
    None,
}

pub enum VolError {
    NoPlaying,
}

pub struct Mpd<'a> {
    stream: Stream,
    //status: Status,
    addr: &'a str,
    stdout: &'a mut StdoutLock<'a>,
}

pub struct Volume(u8);

impl Volume {
    pub fn from_pair(pair: &(String, String)) -> Result<u8, ParseIntError> {
        pair.1.parse()
    }
}

impl<'a> Mpd<'a> {
    pub fn new(stream: Stream, addr: &'a str, stdout: &'a mut StdoutLock<'a>) -> Self {
        //let status = Status::from(&stream.command())
        Self {
            stream,
            addr,
            stdout,
        }
    }
    pub async fn status(&mut self) -> Result<Status, Box<dyn Error>> {
        static COMMAND: &str = "status";

        let lines = self
            .stream
            .command(COMMAND, &self.addr, &mut self.stdout)
            .await?;

        let status = Status::from_pairs(&lines);

        status.ok_or(ACK.into())
    }

    pub async fn getvol(&mut self) -> Result<u8, String> {
        static COMMAND: &str = "getvol";

        let lines = self
            .stream
            .command(COMMAND, &self.addr, &mut self.stdout)
            .await
            .expect("getvol");

        let vol = lines
            .iter()
            .find(|(key, value)| !key.is_empty() || !value.is_empty());

        let Some(keyed) = vol else {
            return Err(String::from("no volume"));
        };

        let Ok(result) = Volume::from_pair(keyed) else {
            return Err(String::from("failed to getvol"));
        };

        Ok(result)
    }

    pub async fn volume(&mut self, interval: u8, increase: bool) -> Result<String, String> {
        static COMMAND: &str = "volume";

        let delta = {
            if increase {
                interval as i8
            } else {
                -(interval as i8)
            }
        };

        let command = format!("{} {}", COMMAND, delta);

        self.stream
            .command(&command, &self.addr, &mut self.stdout)
            .await;

        let vol = self.getvol().await?;

        Ok(vol.to_string())
    }

    pub async fn play(&mut self, index: usize) -> Result<String, String> {
        static COMMAND: &str = "play";

        let command = format!("{COMMAND} {index}");

        match self
            .stream
            .command(&command, &self.addr, &mut self.stdout)
            .await
        {
            Ok(_) => Ok(String::from("")),
            Err(_) => Err(String::from("couldn't play")),
        }
    }

    pub async fn toggle(&mut self) -> Result<String, String> {
        static COMMAND: &str = "pause";

        if self.status().await.expect("couldn't get state").state == State::Stop {
            return Err(String::from("nothing playing"));
        }

        match self
            .stream
            .command(COMMAND, &self.addr, &mut self.stdout)
            .await
        {
            Ok(_) => Ok(String::from("")),
            Err(_) => Err(String::from("couldn't ")),
        }
    }
}
