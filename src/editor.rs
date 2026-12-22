pub mod panel;
pub mod action;

use std::collections::HashMap;
use std::io::Result;

use crate::{editor::action::Action, logger::Logger, workspace::{Workspace, WorkspaceID}};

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

pub struct Editor {
    config: Config,
    pub logger: Logger,
    workspaces: HashMap<WorkspaceID, Workspace>,
    active: WorkspaceID
}

impl Editor {
    pub fn new() -> Result<Editor> {
        let config = Config::dev();
        let logger = Logger::new(&config)?;

        Ok(Editor { 
            config,
            logger,
            workspaces: HashMap::from(
                [(WorkspaceID(0), Workspace::default())]
            ),
            active: WorkspaceID(0), 
        })
    }

    pub fn command(&mut self, action: Action) -> Result<()> {
        self.logger.write_event(format!("Command: {action:?}"))?;

        Ok(())
    }

    fn open_workspace(&mut self, path: &str) -> Result<()> {
        self.workspaces.insert(WorkspaceID(1), Workspace::new(path, "Main".to_string()));
        Ok(())
    }
}