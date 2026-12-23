pub mod panel;
pub mod action;

use std::{collections::HashMap, io::stdout};
use std::io::{Result, Write};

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
struct Size {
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
    pub size: Size,
    pub logger: Logger,
    pub workspaces: HashMap<WorkspaceID, Workspace>,
    pub active: WorkspaceID
}

impl Editor {
    pub fn new() -> Result<Editor> {
        let config = Config::dev();
        let logger = Logger::new(&config)?;
        let size = Size::from_tuple(Terminal::size()?);
        let workspaces = HashMap::from(
                [(WorkspaceID(0), Workspace::default(size.width, size.height))]
            ); 

        Ok(Editor { 
            config,
            size,
            logger,
            workspaces,
            active: WorkspaceID(0), 
        })
    }

    pub fn render(&self) -> Result<()> {
        // Lock stdout avoiding multiple locks and unlocks
        // One lock per frame
        let mut out = stdout().lock();

        // Find active workspace to render it
        // Direct access (no get method) to the HashMap 
        // as we know which workspace is active, 
        // so access it directly
        let ws = &self.workspaces[&self.active]; 
        ws.render(&mut out)?;
        
        // Once all layers are render, flush
        out.flush()?;
        Ok(())
    }

    pub fn command(&mut self, action: Action) -> Result<()> {
        self.logger.write_event(format!("Command: {action:?}"))?;

        Ok(())
    }

    fn open_workspace(&mut self, path: &str) -> Result<()> {
        self.workspaces.insert(WorkspaceID(1), Workspace::new(path, "Main".to_string(), self.size.width, self.size.height));
        Ok(())
    }
}