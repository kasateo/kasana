//! What carries a listener over from the app's earlier name, Sonora: the folders it kept its data
//! in, and the environment variables it read. Nothing here ever deletes or changes the old copy.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The folder name the app used before it was Kasana.
const OLD: &str = "sonora";
/// The folder name it uses now.
const NEW: &str = "kasana";
/// The sub folder of downloaded media, which is large and never written to once saved, so it is
/// linked instead of copied when the disk allows.
const DOWNLOADS: &str = "downloads";

/// Gives every `SONORA_*` variable that is set to its `KASANA_*` name unless that one is set too,
/// so a script written for the earlier name keeps working. It must run before any other thread
/// starts, which is the first thing `main` does.
pub fn adopt_environment() {
    let old: Vec<(OsString, OsString)> = std::env::vars_os()
        .filter(|(name, _)| name.to_string_lossy().starts_with("SONORA_"))
        .collect();
    for (name, value) in old {
        let renamed = name.to_string_lossy().replacen("SONORA_", "KASANA_", 1);
        if std::env::var_os(&renamed).is_none() {
            // SAFETY: called from the start of `main`, before the app spawns any thread.
            unsafe { std::env::set_var(renamed, value) };
        }
    }
}

/// Copies the settings, library and every other folder of the earlier name into the new one on
/// the first launch, before anything reads either. A new folder that already exists is left
/// alone, and so is a missing old one, so this does nothing on every launch after the first.
/// Caches are not carried over, since they are rebuilt. Returns the folders it filled.
pub fn migrate_folders() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = [
        dirs::config_dir(),
        dirs::data_dir(),
        dirs::data_local_dir(),
        dirs::state_dir(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut seen = Vec::new();
    roots.retain(|root| {
        let fresh = !seen.contains(root);
        seen.push(root.clone());
        fresh
    });
    // Cache roots are left out, except where one is also a data root, as on Windows, where the
    // caches come along with the rest.
    roots
        .iter()
        .filter_map(|root| match migrate(&root.join(OLD), &root.join(NEW)) {
            Ok(true) => Some(root.join(NEW)),
            Ok(false) => None,
            Err(error) => {
                log::warn!("migrate: cannot carry {} over: {error}", root.join(OLD).display());
                None
            }
        })
        .collect()
}

/// Copies `old` to `new` when `old` is a folder and `new` does not exist yet. The copy is built
/// beside `new` and renamed into place, so a launch that stops half way leaves no `new` behind
/// to hide the rest. Returns whether it copied.
pub fn migrate(old: &Path, new: &Path) -> io::Result<bool> {
    if new.exists() || !old.is_dir() {
        return Ok(false);
    }
    let staging = new.with_file_name(format!("{NEW}.migrating"));
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    if let Err(error) = copy_tree(old, &staging, false) {
        fs::remove_dir_all(&staging).ok();
        return Err(error);
    }
    fs::rename(&staging, new)?;
    Ok(true)
}

fn copy_tree(from: &Path, to: &Path, linked: bool) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            let downloads = entry.file_name() == DOWNLOADS;
            copy_tree(&entry.path(), &target, linked || downloads)?;
        } else if kind.is_file() {
            if !(linked && fs::hard_link(entry.path(), &target).is_ok()) {
                fs::copy(entry.path(), &target)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn the_old_folder_is_copied_once_and_kept() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("sonora");
        let new = root.path().join("kasana");
        write(&old.join("settings.toml"), "language = \"ru\"");
        write(&old.join("accounts/spotify/credentials.json"), "{}");
        write(&old.join("downloads/a/track.flac"), "audio");

        assert!(migrate(&old, &new).unwrap());
        assert_eq!(
            fs::read_to_string(new.join("settings.toml")).unwrap(),
            "language = \"ru\""
        );
        assert!(new.join("accounts/spotify/credentials.json").exists());
        assert_eq!(
            fs::read_to_string(new.join("downloads/a/track.flac")).unwrap(),
            "audio"
        );
        assert!(old.join("settings.toml").exists(), "the old copy stays");
        assert!(!root.path().join("kasana.migrating").exists());

        write(&new.join("settings.toml"), "language = \"en-US\"");
        assert!(!migrate(&old, &new).unwrap(), "a second launch copies nothing");
        assert_eq!(
            fs::read_to_string(new.join("settings.toml")).unwrap(),
            "language = \"en-US\""
        );
    }

    #[test]
    fn nothing_happens_without_an_old_folder_or_with_a_new_one() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("sonora");
        let new = root.path().join("kasana");
        assert!(!migrate(&old, &new).unwrap());
        assert!(!new.exists());

        write(&old.join("a"), "old");
        write(&new.join("b"), "new");
        assert!(!migrate(&old, &new).unwrap());
        assert!(!new.join("a").exists());
    }
}
