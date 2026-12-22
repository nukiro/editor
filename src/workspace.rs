mod buffer;

use std::{collections::HashMap, path::PathBuf};

use crate::workspace::buffer::{Buffer, BufferID};
use crate::editor::panel::{PanelID, Panel};

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct WorkspaceID(pub u8);

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
    title: String,
    buffers: HashMap<BufferID, Buffer>,
    panels: HashMap<PanelID, Panel>
}

impl Workspace {
    pub fn default() -> Self {
        Self { 
            root: PathBuf::new(), 
            title: "Default".to_string(), 
            buffers: HashMap::from([(BufferID(0), Buffer::background())]), 
            panels: HashMap::from([(PanelID(0), Panel::default())]) 
        }
    }
    
    pub fn new(path: &str, title: String) -> Self {
        Self { 
            root: PathBuf::from(path), 
            title,
            buffers: HashMap::from([(BufferID(0), Buffer::default())]),
            panels: HashMap::from([(PanelID(0), Panel::default())])  
        }
    }
}
