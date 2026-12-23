use std::io::{Result, Write};

use crossterm::{cursor::{Hide, MoveTo, Show}, queue, style::Print, terminal::{Clear, ClearType}};

use crate::{editor::Size, workspace::{Buffer, BufferID}};

#[derive(Debug)]
struct Position {
    x: u16,
    y: u16,
}

impl Position {
    fn zero() -> Self {
        Self { x: 0, y: 0 }
    }
}

#[derive(Debug)]
pub struct View {
    size: Size,
    cursor: Position,
    offset: u16,
    pub buffer: BufferID,
}

impl View {
    fn default(width: u16, height: u16) -> Self {
        Self { size: Size::new(width, height), cursor: Position::zero(), offset: 0, buffer: BufferID(0) }
    }

    fn clear_line(out: &mut impl Write) -> Result<()> {
        queue!(out, Clear(ClearType::CurrentLine))?;
        Ok(())
    }

    fn cursor_hide(out: &mut impl Write) -> Result<()> {
        queue!(out, Hide)?;
        Ok(())
    }

    fn cursor_show(out: &mut impl Write) -> Result<()> {
        queue!(out, Show)?;
        Ok(())
    }

    fn cursor_move(out: &mut impl Write, to: &Position) -> Result<()> {
        queue!(out, MoveTo(to.x, to.y))?;
        Ok(())
    }

    fn cursor_move_to_line(out: &mut impl Write, to: u16) -> Result<()> {
        queue!(out, MoveTo(0, to))?;
        Ok(())
    }

    fn write_line(out: &mut impl Write, line: &String, n: usize) -> Result<()> {
        // first line numbers (seven columns: two for margins, three reserved for numbers)
        queue!(out, Print(format!("  {:>3}  ", n)))?; // for line numbers
        queue!(out, Print(line))?;
        Ok(())
    }

    pub fn render(&self, buffer: &Buffer, out: &mut impl Write) -> Result<()> {
        let start = usize::from(self.offset);
        let end = usize::from(self.offset + self.size.height);

        View::cursor_hide(out)?;

        for (n, line) in buffer.text.iter().skip(start).take(end).enumerate() {
            View::cursor_move_to_line(out, n as u16)?;
            View::clear_line(out)?;
            View::write_line(out, line, n)?;   
        }

        View::cursor_move(out, &self.cursor)?;
        View::cursor_show(out)?;

        out.flush()?;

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
}