use std::path::PathBuf;

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct BufferID(pub u32);

#[derive(Debug)]
pub struct Buffer {
    text: Vec<String>,
    path: PathBuf,
}

impl Buffer {
    pub fn default() -> Self {
        Self { text: vec!["Open a new file".to_string()], path: PathBuf::new() }
    }

    pub fn background() -> Self {
        Self { text: vec!["Welcome".to_string()], path: PathBuf::new() }
    }
}