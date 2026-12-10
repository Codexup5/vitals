//! Explorer and the programs the panel starts for the user: a folder, a selected file, a settings page, a vendor app.

use std::io;
use std::path::Path;
use std::process::Command;

/// Opens a folder in Explorer, or a file selected in its folder.
pub fn reveal(path: &Path) -> io::Result<()> {
    let argument = if path.is_dir() {
        path.display().to_string()
    } else {
        format!("/select,{}", path.display())
    };
    Command::new("explorer.exe").arg(argument).spawn()?;
    Ok(())
}

/// Opens a `ms-settings:` or `ms-windows-store:` target.
pub fn open(target: &str) -> io::Result<()> {
    Command::new("explorer.exe").arg(target).spawn()?;
    Ok(())
}

/// Starts a program.
pub fn start(exe: &Path) -> io::Result<()> {
    Command::new(exe).spawn()?;
    Ok(())
}
