use std::{io::{Result, Write}, time::Instant};

use crate::editor::buffer::Buffer;

pub trait Renderer {
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>, instant: &Instant) -> Result<()>;
}
