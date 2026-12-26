pub const MIXER: &str = "mixer";

pub struct Idle {
    subsystem: Box<str>,
}

impl Idle {
    pub fn new(subsystem: &str) -> Self {
        let subsystem = subsystem.to_string();
        Self {
            subsystem: subsystem.into_boxed_str(),
        }
    }
}
