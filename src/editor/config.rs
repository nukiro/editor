pub enum Environment {
    Dev,
}

pub struct Config {
    pub environment: Environment,
    pub log: String,
}

impl Config {
    pub fn dev() -> Self {
        Self { environment: Environment::Dev, log: "/tmp/code.log".to_string() }
    }
}