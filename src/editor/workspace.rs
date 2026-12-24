use std::{collections::HashMap, io::{Result, Write}, path::PathBuf, time::Duration};

use crate::editor::{buffer::{Buffer, BufferID}, panel::{Panel, PanelID}, renderer::Renderer, view::{BaseView, View}};

#[derive(Eq, Hash, PartialEq)]
pub struct WorkspaceID(pub u8);

pub struct Workspace {
    root: PathBuf,
    title: String,
    tick: Option<u64>,
    pub buffers: HashMap<BufferID, Buffer>,
    pub panels: HashMap<PanelID, Panel>,
    pub active: PanelID,
}

impl Workspace {
    pub fn default() -> Self {
        Self { 
            root: PathBuf::new(), 
            title: "Default".to_string(),
            tick: Some(1000), 
            buffers: HashMap::from([(BufferID(0), Buffer::new())]), 
            panels: HashMap::from([(PanelID(0), Panel::new(View::Base(BaseView::new())))]),
            active: PanelID(0)
        }
    }

    // pub fn new(path: &str, title: String, width: u16, height: u16) -> Self {
    //     Self { 
    //         root: PathBuf::from(path), 
    //         title,
    //         size: Size::new(width, height),
    //         tick: None,
    //         buffers: HashMap::from([(BufferID(0), Buffer::default())]),
    //         panels: HashMap::from([(PanelID(0), Panel::default(width, height))]),
    //         active: PanelID(0)
    //     }
    // }

    pub fn tick(&self) -> Duration {
        if let Some(t) = self.tick {
            return Duration::from_millis(t);
        }
        Duration::from_millis(5000)
    }

    fn get_active_panel(&self) -> &Panel {
        &self.panels[&self.active]
    }

    fn get_buffer(&self, id: &BufferID) -> &Buffer {
        &self.buffers[id]
    }

}

impl Renderer for Workspace {
    fn render(&self, out: &mut impl Write, _: Option<&Buffer>) -> Result<()> {
        // Render::write_line(out, &self.title, 0)?;
    
        let panel = self.get_active_panel();
        let view = panel.get_active_view();
        let buffer = self.get_buffer(view.get_buffer_id());
    
        panel.render(out, Some(buffer))?;
    
        Ok(())
    }
}
