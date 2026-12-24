use std::io::{Write, Result};

use crate::editor::buffer::Buffer;

pub trait Renderer {
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>) -> Result<()>;
}
