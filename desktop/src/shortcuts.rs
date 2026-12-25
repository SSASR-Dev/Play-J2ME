//! The game's entry in the menu of a Linux desktop and one on the desktop itself, made at the first start. Wayland needs
//! the one in the menu: it gives a window the icon of the entry that has the window's name.
use crate::storage;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The name of the window and of the entries.
pub const ID: &str = "dev.ssasr.play.j2me";
const ICON: &[u8] = include_bytes!("../../build/icon-192.png");

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn make() {
    let (Some(folder), Some(home), Ok(program)) = (storage::folder(), var("HOME"), std::env::current_exe()) else { return };
    storage::save("icon.png", ICON);
    let entry = entry(&program, &folder.join("icon.png"));
    let first = storage::load("shortcuts").is_none();
    let menu = var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share")).join("applications");
    for place in [Some(menu), desktop(&home)].into_iter().flatten() {
        let path = place.join(format!("{ID}.desktop"));
        // Later starts only correct the entries, for a program that has moved. Deleted ones stay deleted.
        if (first || path.exists()) && std::fs::read_to_string(&path).ok().as_ref() != Some(&entry) {
            let done = std::fs::create_dir_all(&place)
                .and_then(|_| std::fs::write(&path, &entry))
                // Desktops only start entries from the desktop that may be executed.
                .and_then(|_| std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)));
            if let Err(e) = done {
                eprintln!("could not write {}: {e}", path.display());
            }
        }
    }
    storage::save("shortcuts", b"");
}

/// The folder whose files are shown on the desktop; its name depends on the user's language.
fn desktop(home: &Path) -> Option<PathBuf> {
    let config = var("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
    let dirs = std::fs::read_to_string(config.join("user-dirs.dirs")).unwrap_or_default();
    let set = dirs.lines().find_map(|l| l.trim().strip_prefix("XDG_DESKTOP_DIR="));
    let folder = match set.map(|v| v.trim_matches('"')) {
        Some(v) => v.strip_prefix("$HOME").map_or_else(|| v.into(), |rest| home.join(rest.trim_start_matches('/'))),
        None => home.join("Desktop"),
    };
    // The home folder here means that there is no desktop.
    (folder != home && folder.is_dir()).then_some(folder)
}

fn entry(program: &Path, icon: &Path) -> String {
    // The desktop entry specification escapes once for the command line and once more for the file.
    let mut command = String::new();
    for c in program.to_string_lossy().chars() {
        match c {
            '\\' => command += r"\\\\",
            '"' | '`' | '$' => {
                command += r"\\";
                command.push(c);
            }
            '%' => command += "%%",
            _ => command.push(c),
        }
    }
    let icon = icon.to_string_lossy().replace('\\', r"\\");
    format!(
        "[Desktop Entry]\nType=Application\nName=SSASR J2ME\nComment=Play the J2ME port of SSASR, now better then ever on your computer\n\
         Exec=\"{command}\"\nIcon={icon}\nTerminal=false\nCategories=Game;\nStartupWMClass={ID}\n"
    )
}
