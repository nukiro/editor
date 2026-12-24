mod panel;
mod view;
pub mod action;
mod renderer;
pub mod workspace;
mod buffer;
mod config;
mod logger;

use std::time::Instant;
use std::{collections::HashMap, io::stdout};
use std::io::{Result, Write};

use crate::editor::config::Config;
use crate::editor::logger::Logger;
use crate::editor::workspace::{Workspace, WorkspaceID};
use crate::terminal::render::Render;
use crate::editor::renderer::Renderer;

pub struct Editor {
    start: Instant,
    config: Config,
    logger: Logger,
    workspaces: HashMap<WorkspaceID, Workspace>,
    active: WorkspaceID
}

impl Editor {
    pub fn new() -> Result<Editor> {
        let config = Config::dev();
        let logger = Logger::new(&config)?;

        let ws_landing = Workspace::landing();
        let ws_zero = Workspace::zero();

        Ok(Editor { 
            start: Instant::now(),
            config,
            logger,
            active: ws_landing.0,
            workspaces: HashMap::from([ws_landing, ws_zero]),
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

    pub fn print(&mut self) -> Result<()> {
        let i = self.start.elapsed().as_secs() as usize % 4;
        self.logger.write_info(i)?;
        self.logger.write_info(self.start.elapsed().as_secs())?;
        // Lock stdout avoiding multiple locks and unlocks
        // One lock per frame
        let mut out = stdout().lock();

        Render::cursor_hide(&mut out)?;
        
        // Find active workspace and render it
        self.get_active_workspace().render(&mut out, None)?;
        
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