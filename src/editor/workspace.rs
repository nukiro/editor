use std::{collections::HashMap, io::{Result, Write}, path::PathBuf, time::Duration};

use crate::{editor::{buffer::{Buffer, BufferID}, panel::{Panel, PanelID}, renderer::Renderer, view::{BaseView, View}}, terminal::render::Render};

#[derive(Eq, Hash, PartialEq, Clone, Copy)]
pub struct WorkspaceID(pub u8);

impl WorkspaceID {
    fn label(&self) -> String {
        format!("Workspace {}", self.0)
    }
}

// impl fmt::Display for WorkspaceID {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         write!(f, "Workspace: {}", self)
//     }
// }

pub struct Workspace {
    id: WorkspaceID,
    root: Option<PathBuf>,
    title: Option<String>,
    tick: Option<u64>,
    buffers: Option<HashMap<BufferID, Buffer>>,
    panels: HashMap<PanelID, Panel>,
    active: PanelID,
}

impl Workspace {
    pub fn zero() -> (WorkspaceID, Self) {
        let p = Panel::zero();
        let id = WorkspaceID(0);
        (
            id,
            Self { 
                id, 
                root: None, 
                title: None,
                tick: None, 
                buffers: None, 
                active: p.0,
                panels: HashMap::from([p]),
            }
        )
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
        if let Some(hb) = &self.buffers {
            return &hb[id];
        } else {
            panic!("You passed a buffer ID and the workspace has not buffer hashmap defined.")
        }
    }

}

impl Renderer for Workspace {
    fn render(&self, out: &mut impl Write, _: Option<&Buffer>) -> Result<()> {
        if let Some(title) = &self.title {
            Render::write(out, title, 0)?;
        } else {
            Render::write(out, &self.id.label(), 0)?;
        }

        let panel = self.get_active_panel();
        let view = panel.get_active_view();

        if let Some(b) = view.get_buffer_id() {
            let buffer = self.get_buffer(b);
            panel.render(out, Some(buffer))?;
            return Ok(());
        }
    
        panel.render(out, None)?;
    
        Ok(())
    }
}
