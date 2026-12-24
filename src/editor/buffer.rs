use std::path::PathBuf;

#[derive(Eq, Hash, PartialEq)]
pub struct BufferID(pub u32);

pub struct Buffer {
    pub text: Vec<String>,
    path: Option<PathBuf>,
}

impl Buffer {
    pub fn zero() -> Self {
        Self { text: vec![], path: None }
    }
}