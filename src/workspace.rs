use std::{collections::HashMap, io::{Result, Write}, path::PathBuf, time::Duration};

use crate::{editor::{Size, panel::{Panel, PanelID}}, terminal::render::Render};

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
        Self { text: vec!["Welcome to the editor".to_string(), "This is the default Workspace".to_string()], path: PathBuf::new() }
    }
}

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct WorkspaceID(pub u8);

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
    title: String,
    size: Size,
    tick: Option<u64>,
    pub buffers: HashMap<BufferID, Buffer>,
    pub panels: HashMap<PanelID, Panel>,
    pub active: PanelID,
}

impl Workspace {
    pub fn default(width: u16, height: u16) -> Self {
        Self { 
            root: PathBuf::new(), 
            title: "Default".to_string(),
            size: Size::new(width, height),
            tick: Some(500), 
            buffers: HashMap::from([(BufferID(0), Buffer::background())]), 
            panels: HashMap::from([(PanelID(0), Panel::default(width, height))]),
            active: PanelID(0)
        }
    }

    pub fn new(path: &str, title: String, width: u16, height: u16) -> Self {
        Self { 
            root: PathBuf::from(path), 
            title,
            size: Size::new(width, height),
            tick: None,
            buffers: HashMap::from([(BufferID(0), Buffer::default())]),
            panels: HashMap::from([(PanelID(0), Panel::default(width, height))]),
            active: PanelID(0)
        }
    }

    pub fn tick(&self) -> Duration {
        if let Some(t) = self.tick {
            return Duration::from_millis(t);
        }
        Duration::from_millis(1000)
    }

    fn get_active_panel(&self) -> &Panel {
        &self.panels[&self.active]
    }

    fn get_buffer(&self, id: &BufferID) -> &Buffer {
        &self.buffers[id]
    }

    pub fn render(&self, out: &mut impl Write) -> Result<()> {
        Render::write_line(out, &self.title, 0)?;

        let panel = self.get_active_panel();
        let buffer = self.get_buffer(panel.get_active_buffer());

        panel.render(out, buffer)?;

        Ok(())
    }
}
