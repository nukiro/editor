use std::io::{Result, Write};

use crate::{editor::{Size, view::CodeView, renderer::Renderer}, terminal::render::{Position, Render}, workspace::{Buffer, BufferID}};

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct PanelID(pub u32);

#[derive(Debug)]
pub struct Panel {
    size: Size,
    views: Vec<CodeView>,
    active: usize, // indicate active view within the panel 
}

impl Panel {
    pub fn default(width: u16, height: u16) -> Self {
        Self { size: Size::new(width, height), views: vec![CodeView::default(width, height)], active: 0 }
    }

    fn get_active_view(&self) -> &CodeView {
        &self.views[self.active]
    }

    pub fn get_active_buffer(&self) -> &BufferID {
        self.get_active_view().get_active_buffer_id()
    }

    pub fn render(&self, out: &mut impl Write, buffer: &Buffer) -> Result<()> {
        self.get_active_view().render(out, buffer)?;
        Ok(())
    }
}