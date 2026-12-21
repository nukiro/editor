mod editor;
mod workspace;

use crate::editor::Editor;

fn main() -> Result<(), std::io::Error>{
    let mut editor = Editor::new();
    editor.open_workspace(".")?;
    println!("{:#?}", editor);

    Ok(())
}
