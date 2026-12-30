//! Moving `settings.toml` in and out of the app: where it lives, a copy of it to export, and a
//! replacement read from another file or the defaults. Added in this fork.

use std::path::Path;

use archive::files::replace;
use gpui::Context;

use super::{AppSettings, FileChanges, file};

impl AppSettings {
    /// Where `settings.toml` lives.
    pub fn file_path(&self) -> &Path {
        &self.path
    }

    /// The text of `settings.toml` as last read or written, which is what an export copies. A
    /// file never written reads as just its header.
    pub fn export_text(&self) -> String {
        match &self.disk {
            Some(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            None => file::HEADER.to_owned(),
        }
    }

    /// Replaces `settings.toml` with `text` and applies it at once, as an edit of the file by hand
    /// would. A text that does not read as settings is refused with the line to fix, and the
    /// current settings stay.
    pub fn import_text(&mut self, text: &str, cx: &mut Context<Self>) -> Result<(), usize> {
        file::read(text)?;
        if let Err(error) = replace(&self.path, text.as_bytes()) {
            log::warn!("settings: cannot write {}: {error:#}", self.path.display());
            return Err(0);
        }
        self.reload_files(
            FileChanges {
                settings: true,
                themes: false,
                profiles: false,
            },
            cx,
        );
        Ok(())
    }

    /// Sets every preference of `settings.toml` back to the defaults of this build, leaving the
    /// file holding only its header.
    pub fn reset_all(&mut self, cx: &mut Context<Self>) {
        self.import_text(file::HEADER, cx).ok();
    }
}
