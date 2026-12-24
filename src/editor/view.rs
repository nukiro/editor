use std::io::{Result, Write};

use crate::{editor::{buffer::{Buffer, BufferID}, renderer::Renderer}, terminal::render::{Position, Render}};

pub enum View {
    Base(BaseView)
}

impl View {
    pub fn get_buffer_id(&self) -> Option<&BufferID> {
        match self {
            View::Base(v) => v.get_buffer_id()
        }
    }
}

impl Renderer for View {
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>) -> Result<()> {
        match self {
            View::Base(v) => v.render(out, buffer)
        }
    }
}

impl From<BaseView> for View {
    fn from(v: BaseView) -> Self {
        View::Base(v)
    }
}

pub struct BaseView {
    cursor: Position,
    active: Option<BufferID>,
}

impl BaseView {
    pub fn new() -> Self {
        Self { cursor: Position::zero(), active: None }
    }

    fn get_buffer_id(&self) -> Option<&BufferID> {
        self.active.as_ref()
    }
}

impl Renderer for BaseView {
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>) -> Result<()> {
        if let Some(buff) = buffer {
            for (n, line) in buff.text.iter().enumerate() {
                Render::write_line(out, line, n)?;   
            }
            Render::cursor_move(out, &self.cursor)?;
        }

        Ok(())
    }
}

// pub struct CodeView {
//     base: BaseView,
//     active: BufferID,
//     offset: u16,
//     margin: usize, 
// }

// impl Renderer for CodeView {
//     fn new(width: u16, height: u16) -> Self {
//         Self { 
//             base: View {
//                 size: Size::new(width, height), 
//                 cursor: Position::zero()
//             },
//             active: BufferID(0),
//             offset: 0, 
//             margin: 1
//         }
//     }

//     fn get_buffer_id(&self) -> Option<&BufferID> {
//         Some(&self.active)
//     }

//     fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>) -> Result<()> {
//         if let Some(b) = buffer {
//             for (n, line) in b.text.iter()
//                 .skip(self.offset as usize)
//                 .take(self.base.size.height as usize)
//                 .enumerate() 
//             {
//                 Render::write_line(out, line, n + self.margin)?;   
//             }
    
//             Render::cursor_move(out, &self.base.cursor)?;
//         }

//         Ok(())
//     }
// }