use std::path::PathBuf;

#[derive(Eq, Hash, PartialEq)]
pub struct BufferID(pub u32);

pub struct Buffer {
    pub text: Vec<String>,
    path: PathBuf,
}

impl Buffer {
    pub fn new() -> Self {
        Self { text: vec![], path: PathBuf::new() }
    }
}