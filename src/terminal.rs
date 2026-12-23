mod handler;
mod key;

use crossterm::{cursor::MoveTo, event::{poll, read}, execute, terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size}};

use crate::editor::{Editor, action::Action};
use crate::terminal::handler::Handler;

use std::{io::{Result, stdout}, time::Duration};

pub struct Terminal {}

impl Terminal {
    pub fn size() -> Result<(u16, u16)> {
        size()
    }

    pub fn open() -> Result<()> {
        enable_raw_mode()?;

        execute!(stdout(), EnterAlternateScreen)?;
        execute!(stdout(), Clear(ClearType::All))?;
        execute!(stdout(), MoveTo(0,0))?;
        
        Ok(())
    }
    pub fn exit() -> Result<()> {
        execute!(stdout(), Clear(ClearType::All))?;
        execute!(stdout(), LeaveAlternateScreen)?;
        
        disable_raw_mode()?;
        
        Ok(())
    }

    pub fn repl(mut editor: Editor) -> Result<()> {
        // Render the active workspace before the loop
        editor.render()?;

        loop {
            // poll() wakes the sleepy thread even n milliseconds. 
            // Returns true if there is an event to handle.
            // Returns false if there is nothing to handle.
            if poll(Duration::from_millis(1000))? {
                let action = Handler::handle(read()?);

                // First check if the user wants to quit the editor
                if matches!(action, Action::Quit) {
                    editor.logger.write_event("Quitting the editor")?;
                    // Break the repl loop to quit editor
                    break;
                }
                // then send the event to the editor to perform the command
                if action == Action::Void { continue; }
                editor.command(action)?;


                // Get all queue events if there is any, handle and perform them
                while poll(Duration::ZERO)? {
                    let action = Handler::handle(read()?);                 
                    
                    // First check if the user wants to quit the editor
                    if matches!(action, Action::Quit) {
                        editor.logger.write_event("Quitting the editor")?;
                        // Break the repl loop to quit editor
                        break;
                    }
                    // then send the event to the editor to perform the command
                    if action == Action::Void { continue; }
                    editor.command(action)?;
                }
    
                editor.render()?;
                
            }
        }

        Ok(())
    }
}