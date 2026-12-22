use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::editor::action::Action;


pub struct Key {
    code: KeyCode,
    modifiers: KeyModifiers,
}

impl Key {
    fn new(event: KeyEvent) -> Self {
        Self { code: event.code, modifiers: event.modifiers }
    }

    pub fn manage(event: KeyEvent) -> Action {
        let key = Key::new(event);

        match key.modifiers {
            m if m == (KeyModifiers::CONTROL | KeyModifiers::ALT) => Key::editor_key(key.code),
            _ => Action::Void,
        }
    }

    fn editor_key(code: KeyCode) -> Action {
        match code {
            KeyCode::Char('q') => Action::Quit,
            _ => Action::Void,
        }
    }
}