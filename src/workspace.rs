use std::path::PathBuf;

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct WorkspaceID(pub u32);

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
    title: String,
}

impl Workspace {
    pub fn default() -> Self {
        Self { root: PathBuf::new(), title: "Default".to_string() }
    }
    pub fn new(path: &str, title: String) -> Self {
        Self { root: PathBuf::from(path), title }
    }
}
