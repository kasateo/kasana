//! Where Kasana keeps its files. Every crate reaches this one under the name `dirs`, so a call
//! such as `dirs::cache_dir()` asks here first.
//!
//! `KASANA_HOME` names one folder for everything: settings, library, accounts, caches and logs.
//! That is how Kasana is carried on a stick, and how a second copy runs beside the first without
//! reading or changing anything of it. Without the variable the system's own folders are used.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The variable that names the one folder everything goes to.
pub const HOME: &str = "KASANA_HOME";

static OWN: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Keeps everything in `folder`, for a platform whose system folders cannot be asked, such as
/// Android. It only takes hold before the first folder is read.
pub fn settle(folder: PathBuf) {
    let _ = OWN.set(Some(folder));
}

/// The folder `KASANA_HOME` names, or `None` while Kasana uses the system's folders. A relative
/// path is read from the folder Kasana was started in. A copy with a folder of its own leaves
/// what the whole system shares alone, such as the link scheme and the login entry.
pub fn own() -> Option<&'static Path> {
    OWN.get_or_init(|| {
        let named = std::env::var_os(HOME).filter(|name| !name.is_empty())?;
        let named = PathBuf::from(named);
        Some(std::path::absolute(&named).unwrap_or(named))
    })
    .as_deref()
}

/// The folder of the settings.
pub fn config_dir() -> Option<PathBuf> {
    within("config").or_else(system_dirs::config_dir)
}

/// The folder of data that may follow the user to another computer.
pub fn data_dir() -> Option<PathBuf> {
    within("data").or_else(system_dirs::data_dir)
}

/// The folder of data that stays on this computer.
pub fn data_local_dir() -> Option<PathBuf> {
    within("data").or_else(system_dirs::data_local_dir)
}

/// The folder of files that can be made again.
pub fn cache_dir() -> Option<PathBuf> {
    within("cache").or_else(system_dirs::cache_dir)
}

/// The folder of logs, `None` where the system has none.
pub fn state_dir() -> Option<PathBuf> {
    within("state").or_else(system_dirs::state_dir)
}

/// The user's own home folder, whatever `KASANA_HOME` says.
pub fn home_dir() -> Option<PathBuf> {
    system_dirs::home_dir()
}

/// The user's documents, where a file dialog starts.
pub fn document_dir() -> Option<PathBuf> {
    system_dirs::document_dir()
}

/// The user's pictures, where a picture is saved.
pub fn picture_dir() -> Option<PathBuf> {
    system_dirs::picture_dir()
}

/// The user's music, where a file dialog starts.
pub fn audio_dir() -> Option<PathBuf> {
    system_dirs::audio_dir()
}

fn within(name: &str) -> Option<PathBuf> {
    own().map(|own| own.join(name))
}
