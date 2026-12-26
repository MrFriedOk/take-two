pub struct Idle {
    subsystem: Box<str>,
}

impl Idle {
    pub fn new(subsystem: String) -> Self {
        Self {
            subsystem: subsystem.into_boxed_str(),
        }
    }
}
