use std::io::{Result, Write};

use crate::{editor::Size, terminal::render::{Position, Render}, workspace::{Buffer, BufferID}};

#[derive(Debug)]
pub struct View {
    size: Size,
    cursor: Position,
    offset: u16,
    margin: usize, 
    pub active: BufferID,
}

impl View {
    fn default(width: u16, height: u16) -> Self {
        Self { size: Size::new(width, height), cursor: Position::zero(), offset: 0, margin: 1, active: BufferID(0) }
    }

    fn get_active_buffer_id(&self) -> &BufferID {
        &self.active
    }

    fn render(&self, out: &mut impl Write, buffer: &Buffer) -> Result<()> {
        let start = usize::from(self.offset);
        let end = usize::from(self.offset + self.size.height);

        for (n, line) in buffer.text.iter().skip(start).take(end).enumerate() {
            Render::write_line(out, line, n + self.margin)?;   
        }

        Render::cursor_move(out, &self.cursor)?;

        Ok(())
    }
}

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct PanelID(pub u32);

#[derive(Debug)]
pub struct Panel {
    size: Size,
    pub views: Vec<View>,
    pub active: usize, // indicate active view within the panel 
}

impl Panel {
    pub fn default(width: u16, height: u16) -> Self {
        Self { size: Size::new(width, height), views: vec![View::default(width, height)], active: 0 }
    }

    fn get_active_view(&self) -> &View {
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