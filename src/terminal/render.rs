use std::io::{Result, Write};
use crossterm::{cursor::{Hide, MoveTo, Show}, queue, style::Print, terminal::{BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate}};

#[derive(Debug)]
pub struct Position {
    pub x: u16,
    pub y: u16,
}

impl Position {
    pub fn zero() -> Self {
        Self { x: 0, y: 0 }
    }
}

pub struct Render {}

impl Render {
    pub fn begin_sync(out: &mut impl Write) -> Result<()> {
        queue!(out, BeginSynchronizedUpdate)?;
        Ok(())
    }

    pub fn end_sync(out: &mut impl Write) -> Result<()> {
        queue!(out, EndSynchronizedUpdate)?;
        Ok(())
    }

    pub fn cursor_hide(out: &mut impl Write) -> Result<()> {
        queue!(out, Hide)?;
        Ok(())
    }
    
    pub fn cursor_show(out: &mut impl Write) -> Result<()> {
        queue!(out, Show)?;
        Ok(())
    }
    
    pub fn cursor_move(out: &mut impl Write, to: &Position) -> Result<()> {
        queue!(out, MoveTo(to.x, to.y))?;
        Ok(())
    }
    
    pub fn clear_line(out: &mut impl Write) -> Result<()> {
        queue!(out, Clear(ClearType::CurrentLine))?;
        Ok(())
    }

    pub fn go_to_line(out: &mut impl Write, to: u16) -> Result<()> {
        queue!(out, MoveTo(0, to))?;
        Ok(())
    }

    pub fn write(out: &mut impl Write, line: &String, n: usize) -> Result<()> {
        Render::go_to_line(out, n as u16)?;
        Render::clear_line(out)?;
        queue!(out, Print(line))?;
        Ok(())
    }

    pub fn write_line(out: &mut impl Write, line: &String, n: usize) -> Result<()> {
        Render::go_to_line(out, n as u16)?;
        Render::clear_line(out)?;
        // first line numbers (seven columns: two for margins, three reserved for numbers)
        queue!(out, Print(format!("  {:>3}  ", n)))?; // for line numbers
        queue!(out, Print(line))?;
        Ok(())
    }

    pub fn animate(out: &mut impl Write, character: char, n: usize) -> Result<()> {
        Render::go_to_line(out, n as u16)?;
        Render::clear_line(out)?;
        queue!(out, Print(character))?;
        Ok(())
    }
}