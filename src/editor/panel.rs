use std::{io::{Result, Write}, time::Instant};

use crate::editor::{buffer::Buffer, view::{HomeView, LandingView, View}};
use crate::editor::renderer::Renderer;

#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
pub struct PanelID(pub u32);

impl PanelID {
    fn zero() -> Self {
        PanelID(0)
    }
}

pub struct Panel {
    views: Vec<View>,
    active: usize, // indicate the active view
}

impl Panel {
    pub fn landing() -> (PanelID, Self) {
        (
            PanelID::zero(), 
            Self { views: vec![View::Landing(LandingView::new()).into()], active: 0 }
        )
    }

    pub fn zero() -> (PanelID, Self) {
        (
            PanelID::zero(), 
            Self { views: vec![View::Home(HomeView::new()).into()], active: 0 }
        )
    }

    pub fn get_active_view(&self) -> &View {
        &self.views[self.active]
    }
}

impl Renderer for Panel {
    fn render(&self, out: &mut impl Write, buffer: Option<&Buffer>, instant: &Instant) -> Result<()> {
        self.get_active_view().render(out, buffer, instant)?;
        Ok(())
    }
}