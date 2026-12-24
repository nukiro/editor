use std::{io::{Result, Write}, time::Instant};

use crate::{editor::{buffer::{Buffer, BufferID}, renderer::Renderer}, terminal::render::{Position, Render}};

const MARGIN: usize = 1;

pub enum View {
    Base(BaseView),
    Landing(LandingView),
    Home(HomeView),
}

impl View {
    pub fn get_buffer_id(&self) -> Option<&BufferID> {
        match self {
            View::Base(v) => v.get_buffer_id(),
            View::Landing(v) => v.base.get_buffer_id(),
            View::Home(v) => v.base.get_buffer_id(),
        }
    }
}

impl Renderer for View {
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>, instant: &Instant) -> Result<()> {
        match self {
            View::Base(v) => v.render(out, buffer, instant),
            View::Landing(v) => v.render(out, buffer, instant),
            View::Home(v) => v.render(out, buffer, instant),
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
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>, _: &Instant) -> Result<()> {
        if let Some(buff) = buffer {
            for (n, line) in buff.text.iter().enumerate() {
                Render::write(out, line, n)?;   
            }
            Render::cursor_move(out, &self.cursor)?;
        }

        Ok(())
    }
}

pub struct LandingView {
    base: BaseView,
}

impl LandingView {
    pub fn new() -> Self {
        Self { base: BaseView::new() }
    }
}

impl Renderer for LandingView {
    fn render(&self, out: &mut impl Write, _: Option<&Buffer>, instant: &Instant) -> Result<()> {
        let spinner = ['|', '/', '-', '\\'];
        let i = (instant.elapsed().as_millis() / 100) as usize % spinner.len();
        Render::animate(out, spinner[i], 0)?;
        Render::write(out, &"Welcome".to_string(), 1)?;
        Ok(()) 
    }
}

pub struct HomeView {
    base: BaseView,
}

impl HomeView {
    pub fn new() -> Self {
        Self { base: BaseView::new() }
    }
}

impl Renderer for HomeView {
    fn render(&self, out: &mut impl Write, _: Option<&Buffer>, _: &Instant) -> Result<()> {
        Render::write(out, &"Open a workspace".to_string(), MARGIN)?;
        Render::write(out, &"Open a file".to_string(), MARGIN + 1)?;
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