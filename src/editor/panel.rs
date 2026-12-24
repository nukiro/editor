use std::io::{Result, Write};

use crate::{editor::{buffer::Buffer, view::View}, terminal::render::{Position, Render}};
use crate::editor::renderer::Renderer;

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct PanelID(pub u32);

pub struct Panel {
    views: Vec<View>,
    active: usize, // indicate the active view
}

impl Panel {
    pub fn new(view: impl Into<View>) -> Self {
        Self { views: vec![view.into()], active: 0 }
    }

    pub fn get_active_view(&self) -> &View {
        &self.views[self.active]
    }
}

impl Renderer for Panel {
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>) -> Result<()> {
        self.get_active_view().render(out, buffer)?;
        Ok(())
    }
}