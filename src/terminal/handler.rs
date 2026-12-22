use crossterm::event::Event;

use crate::{editor::action::Action, terminal::key::Key};

pub struct Handler {}

impl Handler {
    fn get(event: Event) -> Action {
        match event {
            Event::Key(event) => Key::manage(event),
            _ => Action::Void, 
        }
    }

    pub fn handle(event: Event) -> Action {
        let action = Handler::get(event);
        // Check first Editor actions
        if matches!(action, Action::Quit) { return Action::Quit; }

        Action::Void
    }
}