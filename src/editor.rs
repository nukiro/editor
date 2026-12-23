mod renderer;
pub mod panel;
mod view;
pub mod action;

use std::{collections::HashMap, io::stdout};
use std::io::{Result, Write};

use crate::terminal::render::Render;
use crate::{editor::action::Action, logger::Logger, terminal::Terminal, workspace::{Workspace, WorkspaceID}};

enum Environment {
    Dev,
}

pub struct Config {
    pub environment: Environment,
    pub log: String,
}

impl Config {
    fn dev() -> Self {
        Self { environment: Environment::Dev, log: "/tmp/code.log".to_string() }
    }
}

#[derive(Debug)]
pub struct Size {
    width: u16,
    height: u16,
}

impl Size {
    pub fn new(width: u16, height: u16) -> Self {
        Size { width, height }
    }

    fn from_tuple(size: (u16, u16)) -> Self {
        Self { width: size.0, height: size.1 }
    }
}

pub struct Editor {
    config: Config,
    size: Size,
    pub logger: Logger,
    workspaces: HashMap<WorkspaceID, Workspace>,
    active: WorkspaceID
}

impl Editor {
    pub fn new() -> Result<Editor> {
        let config = Config::dev();
        let size = Size::from_tuple(Terminal::size()?);
        let logger = Logger::new(&config)?;
        let workspaces = HashMap::from(
                [(WorkspaceID(0), Workspace::default(size.width - 1, size.height - 1))]
            ); 

        Ok(Editor { 
            config,
            size,
            logger,
            workspaces,
            active: WorkspaceID(0), 
        })
    }

    pub fn get_active_workspace(&self) -> &Workspace {
        // Direct access (no get method) to the HashMap 
        // as we know which workspace is active
        &self.workspaces[&self.active]
    }

    pub fn get_active_workspace_id(&self) -> &WorkspaceID {
        &self.active
    }

    pub fn render(&self) -> Result<()> {
        // Lock stdout avoiding multiple locks and unlocks
        // One lock per frame
        let mut out = stdout().lock();

        Render::cursor_hide(&mut out)?;
        
        // Find active workspace and render it
        self.get_active_workspace().render(&mut out)?;
        
        // Once all layers are render, flush
        Render::cursor_show(&mut out)?;
        out.flush()?;
    
        Ok(())
    }

    // pub fn command(&mut self, action: Action) -> Result<()> {
    //     self.logger.write_event(format!("Command: {action:?}"))?;

    //     Ok(())
    // }
}