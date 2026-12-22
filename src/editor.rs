pub mod panel;

use std::collections::HashMap;

use crate::workspace::{Workspace, WorkspaceID};

#[derive(Debug)]
enum Environment {
    Dev,
}

#[derive(Debug)]
struct Config {
    environment: Environment,
}

#[derive(Debug)]
pub struct Editor {
    config: Config,
    workspaces: HashMap<WorkspaceID, Workspace>,
}

impl Editor {
    pub fn new() -> Self {
        Editor { config: Config { environment: Environment::Dev }, workspaces: HashMap::from(
            [(WorkspaceID(0), Workspace::default())]
        ) }
    }

    pub fn open_workspace(&mut self, path: &str) -> Result<(), std::io::Error> {
        self.workspaces.insert(WorkspaceID(1), Workspace::new(path, "Main".to_string()));
        Ok(())
    }
}