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
struct View {
    cursor: Position,
}

impl View {
    fn default() -> Self {
        Self { cursor: Position::zero() }
    }
}

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct PanelID(pub u32);

#[derive(Debug)]
pub struct Panel {
    views: Vec<View>,
    active: usize, // indicate active view within the panel 
}

impl Panel {
    pub fn default() -> Self {
        Self { views: vec![View::default()], active: 0 }
    }
}