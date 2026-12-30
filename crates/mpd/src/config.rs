use std::{
    fs::{File, read_to_string},
    io::Read,
    path::{Path, PathBuf},
};

use directories::BaseDirs;

pub struct Config {
    path: PathBuf,
    music_directory: Box<Path>,
}

impl Config {
    pub fn new() -> std::io::Result<Self> {
        static MPD: &str = "mpd/mpd.conf";
        let base = BaseDirs::new().expect("genuinely don't know what to say");
        let path = base.config_dir().join(MPD);

        let contents = read_to_string(&path)?;

        println! {"before: {contents}"};

        let separated_lines = contents.split("\n").collect::<Vec<&str>>();

        println!("{separated_lines:?} @ {path:?}");

        let paired_lines = separated_lines
            .iter()
            .map(|unpaired| unpaired.trim_end().split_once(" "));

        let music_directory = path.clone().into_boxed_path();
        Ok(Self {
            path,
            music_directory,
        })
    }

    pub fn write(&mut self) {}
}
