use std::{collections::HashMap, io::{Result, Write}, path::PathBuf};

use crate::editor::panel::{PanelID, Panel};

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct BufferID(pub u32);

#[derive(Debug)]
pub struct Buffer {
    pub text: Vec<String>,
    path: PathBuf,
}

impl Buffer {
    pub fn default() -> Self {
        Self { text: vec!["Open a new file".to_string()], path: PathBuf::new() }
    }

    pub fn background() -> Self {
        Self { text: vec!["Welcome to the editor".to_string()], path: PathBuf::new() }
    }
}

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct WorkspaceID(pub u8);

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
    title: String,
    pub buffers: HashMap<BufferID, Buffer>,
    pub panels: HashMap<PanelID, Panel>,
    pub active: PanelID,
}

impl Workspace {
    pub fn default(width: u16, height: u16) -> Self {
        Self { 
            root: PathBuf::new(), 
            title: "Default".to_string(), 
            buffers: HashMap::from([(BufferID(0), Buffer::background())]), 
            panels: HashMap::from([(PanelID(0), Panel::default(width, height))]),
            active: PanelID(0)
        }
    }

    pub fn new(path: &str, title: String, width: u16, height: u16) -> Self {
        Self { 
            root: PathBuf::from(path), 
            title,
            buffers: HashMap::from([(BufferID(0), Buffer::default())]),
            panels: HashMap::from([(PanelID(0), Panel::default(width, height))]),
            active: PanelID(0)
        }
    }

    pub fn render(&self, out: &mut impl Write) -> Result<()> {
        let p = &self.panels[&self.active];
        let v = &p.views[p.active];

        v.render(&self.buffers[&v.buffer], out)?;

        Ok(())
    }
}
