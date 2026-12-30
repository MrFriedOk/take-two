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

pub enum Error {
    NoConfig,
    BaseDirsFailed,
    MissingMusicDirectory,
}

impl Config {
    pub fn new() -> Result<Self, Error> {
        static MPD: &str = "mpd/mpd.conf";
        let Some(base) = BaseDirs::new() else {
            return Err(Error::BaseDirsFailed);
        };
        let path = base.config_dir().join(MPD);

        let result = read_to_string(&path);

        let Ok(content) = result else {
            return Err(Error::NoConfig);
        };

        let line = content.lines().find(|str| str.contains("music_directory"));

        let Some(music_directory) = line else {
            return Err(Error::MissingMusicDirectory);
        };

        println!("{music_directory}");

        let music_directory = path.clone().into_boxed_path();
        Ok(Self {
            path,
            music_directory,
        })
    }

    pub fn write(&mut self) {}
}
