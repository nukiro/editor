use std::io::{Result, Write};

use crate::{editor::{Size, renderer::Renderer}, terminal::render::{Position, Render}, workspace::{Buffer, BufferID}};

#[derive(Debug)]
struct View {
    size: Size,
    cursor: Position,
    active: BufferID,
}

impl View {
    pub fn default(width: u16, height: u16) -> Self {
        Self { size: Size::new(width, height), cursor: Position::zero(), active: BufferID(0) }
    }
}

#[derive(Debug)]
pub struct CodeView {
    base: View,
    offset: u16,
    margin: usize, 
}

impl CodeView {
    pub fn default(width: u16, height: u16) -> Self {
        Self { base: View::default(width, height), offset: 0, margin: 1 }
    }

    pub fn get_active_buffer_id(&self) -> &BufferID {
        &self.base.active
    }
}

impl Renderer for CodeView {
    fn render(&self, out: &mut impl Write, buffer: &Buffer) -> Result<()> {
        for (n, line) in buffer.text.iter()
            .skip(self.offset as usize)
            .take(self.base.size.height as usize)
            .enumerate() 
        {
            Render::write_line(out, line, n + self.margin)?;   
        }

        Render::cursor_move(out, &self.base.cursor)?;

        Ok(())
    }
}