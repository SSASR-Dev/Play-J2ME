//! Saved games and options, as files in the usual place of the system.
use std::path::PathBuf;

pub fn folder() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base =
        if cfg!(windows) { var("APPDATA") } else { var("XDG_DATA_HOME").or_else(|| Some(var("HOME")?.join(".local/share"))) };
    Some(base?.join("SSASR-J2ME"))
}

pub fn load(name: &str) -> Option<Vec<u8>> {
    std::fs::read(folder()?.join(name)).ok()
}

pub fn save(name: &str, data: &[u8]) {
    let Some(folder) = folder() else { return };
    // Never leaves half a file behind.
    let new = folder.join(format!("{name}.new"));
    let done = std::fs::create_dir_all(&folder)
        .and_then(|_| std::fs::write(&new, data))
        .and_then(|_| std::fs::rename(&new, folder.join(name)));
    if let Err(e) = done {
        eprintln!("could not save to {}: {e}", folder.display());
    }
}
