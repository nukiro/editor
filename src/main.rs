mod editor;
mod logger;
mod workspace;
mod terminal;

use crate::editor::Editor;
use crate::terminal::Terminal;

use std::io::Result;

fn run(editor: Editor) -> Result<()> {
    Terminal::open()?;

    Terminal::repl(editor)?;

    Terminal::exit()?;

    Ok(())
}

fn main() -> Result<()>{
    let editor = Editor::new()?;

     if let Err(e) = run(editor) {
        // Even if there is an error to ensure
        // that we left user terminal as we found it
        Terminal::exit()?;

        // Print error in terminal and exit with 1
        eprintln!("Error: {e}");
        std::process::exit(1);
    }

    Ok(())
}
