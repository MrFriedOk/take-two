use std::fs::File;

use directories::BaseDirs;

pub struct Config {
    path: PathBuf,
    music_directory: Box<Path>,
}

impl Config {
    pub fn new() -> Result<Self> {
        static MPD: &str = "mpd/mpd.conf";
        let base = BaseDirs::new().expect("genuinely don't know what to say");
        let path = base.config_dir().join(MPD);

        let file = File::open(path)?;

        println!("{config}");
        Ok(Self {
            path,
            music_directory,
        })
    }

    pub fn write(&mut self) {}
}
