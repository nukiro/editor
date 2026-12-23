use std::io::{Write, Result};

use crate::workspace::Buffer;

pub trait Renderer {
    fn render(&self, out: &mut impl Write, buffer: &Buffer) -> Result<()>;
}