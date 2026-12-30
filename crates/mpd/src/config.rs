use std::{
    fs::{File, read_to_string},
    io::Read,
    path::{Path, PathBuf},
};

use directories::BaseDirs;

pub struct Config<'a> {
    path: PathBuf,
    music_directory: Box<Path>,
}

impl<'a> Config<'a> {
    pub fn new() -> std::io::Result<Self> {
        static MPD: &str = "mpd/mpd.conf";
        let base = BaseDirs::new().expect("genuinely don't know what to say");
        let path = base.config_dir().join(MPD);

        let contents = read_to_string(&path)?;

        println!("{contents} @ {path:?}");

        let music_directory = path.clone().into_boxed_path();
        Ok(Self {
            path,
            music_directory,
        })
    }

    pub fn write(&mut self) {}
}
