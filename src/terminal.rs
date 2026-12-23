mod handler;
mod key;
pub mod render;

use crossterm::{cursor::MoveTo, event::{poll, read}, execute, terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size}};

use crate::{editor::{Editor, action::Action}, workspace::WorkspaceID};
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

        'main: loop {
            // Check every n ms if there is something
            if !poll(editor.get_active_workspace().tick())? { 
                match editor.get_active_workspace_id() {
                    WorkspaceID(0) => {
                        editor.render()?;
                        continue;
                    }
                    _ => continue
                }
            }
            
            // If there are, process them until there is nothing in the queue
            loop {
                // Process the event
                match Handler::handle(read()?) {
                    Action::Quit => break 'main,
                    Action::Void => {}
                    // action => editor.command(action)?,
                }
                // Break if there is nothing more to process
                if !poll(Duration::ZERO)? { break; }
            }

            // Render once after all events are handled
            editor.render()?;
        }

        Ok(())
    }
}