use std::fs::{File, OpenOptions};
use std::time::{SystemTime, UNIX_EPOCH};
use std::io::Write;
use std::io::Result;
use std::fmt::Display;

use crate::editor::config::Config;


pub enum LogLevel {
    Info,
    Event,
    // Error,
}

impl Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            // LogLevel::Error => "ERROR",
            LogLevel::Event => "EVENT",
            LogLevel::Info => "INFO",
        };

        f.pad(s)
    }
}

pub struct Logger {
    file: File
}

impl Logger {
    pub fn new(config: &Config) -> Result<Self> {        
        Ok(Logger { file: OpenOptions::new().create(true).truncate(true).write(true).open(&config.log)? })
    }

    pub fn write(&mut self, level: LogLevel, msg: impl Display) -> Result<()> {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        
        let msg = msg.to_string();
        writeln!(self.file, "{ts} | {level:<6} | {msg}")
    }

    // pub fn write_error(&mut self, msg: impl Display) -> Result<()> {
    //     self.write(LogLevel::Error, msg)
    // }

    pub fn write_event(&mut self, msg: impl Display) -> Result<()> {
        self.write(LogLevel::Event, msg)
    }

    pub fn write_info(&mut self, msg: impl Display) -> Result<()> {
        self.write(LogLevel::Info, msg)
    }
}