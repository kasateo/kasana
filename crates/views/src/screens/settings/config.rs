//! The settings file itself, as rows on the General page: where it lives, a copy to and from a
//! file of the user's choosing, and a way back to the defaults of this build. Added in this fork.

use gpui::prelude::*;
use gpui::{AnyElement, ClipboardItem, Context, PathPromptOptions, SharedString, div};
use i18n::t;
use state::{Outcome, Toast, Toasts};
use ui::Button;

use super::Row;
use super::SettingsView;
use crate::shared::confirm::{Confirm, Kind};

/// The largest settings file an import reads, far above any real one.
const MAX_IMPORT: u64 = 1 << 20;
/// The name an export starts with in the save dialog.
const EXPORT_NAME: &str = "kasana-settings.toml";

impl SettingsView {
    /// The row with the buttons that open the folder holding `settings.toml` and copy its path.
    pub(super) fn config_file_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let path = self.settings.read(cx).file_path().to_owned();
        let folder = path.parent().map(ToOwned::to_owned);
        let copied = path.display().to_string();

        let open = Button::new("settings-file-open")
            .small()
            .outline()
            .label(t!("settings-config-open-folder"))
            .disabled(folder.is_none())
            .on_click(move |_, _, _| {
                let Some(folder) = &folder else { return };
                if let Err(error) = open::that_detached(folder) {
                    log::warn!("settings: cannot open {}: {error}", folder.display());
                }
            });
        let copy = Button::new("settings-file-copy")
            .small()
            .outline()
            .label(t!("settings-config-copy-path"))
            .on_click(move |_, _, cx| {
                cx.write_clipboard(gpui::ClipboardKind::Standard, ClipboardItem::new_string(copied.clone()));
                Toasts::show(Outcome::Done, "toast-settings-path-copied", cx);
            });

        Row::new(t!("settings-config-file"), pair(open, copy)).into_any_element()
    }

    /// The row with the buttons that write the settings to a file and read them back from one.
    pub(super) fn config_transfer_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let export = Button::new("settings-export")
            .small()
            .outline()
            .label(t!("settings-config-export"))
            .on_click(cx.listener(|this, _, _, cx| this.export_settings(cx)));
        let import = Button::new("settings-import")
            .small()
            .outline()
            .label(t!("settings-config-import"))
            .on_click(cx.listener(|this, _, _, cx| this.import_settings(cx)));

        Row::new(t!("settings-config-backup"), pair(export, import)).into_any_element()
    }

    /// The row with the button that sets every preference back to the defaults, once confirmed.
    pub(super) fn config_reset_row(&self, _cx: &mut Context<Self>) -> AnyElement {
        let settings = self.settings.clone();
        let reset = Button::new("settings-reset-all")
            .small()
            .secondary()
            .label(t!("settings-config-reset-button"))
            .on_click(move |_, _, cx| {
                let settings = settings.clone();
                Confirm::ask(
                    Kind::ResetSettings,
                    move |cx| settings.update(cx, |settings, cx| settings.reset_all(cx)),
                    cx,
                );
            });

        Row::new(t!("settings-config-reset"), reset).into_any_element()
    }

    /// Asks where to save and writes the settings file there.
    fn export_settings(&mut self, cx: &mut Context<Self>) {
        let text = self.settings.read(cx).export_text();
        let directory = dirs::document_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_default();
        let receiver = cx.prompt_for_new_path(&directory, Some(EXPORT_NAME));
        self.config_task = Some(cx.spawn(async move |_, cx| {
            let path = match receiver.await {
                Ok(Ok(path)) => path,
                Ok(Err(error)) => {
                    log::warn!("settings: cannot open the file dialog: {error:#}");
                    cx.update(|cx| Toasts::show(Outcome::Failed, "toast-file-dialog-failed", cx));
                    None
                }
                Err(_) => None,
            };
            let Some(path) = path else { return };
            let written = cx
                .background_spawn({
                    let path = path.clone();
                    async move { std::fs::write(path, text) }
                })
                .await;
            cx.update(|cx| match written {
                Ok(()) => Toasts::show(Outcome::Done, "toast-settings-exported", cx),
                Err(error) => {
                    log::warn!("settings: cannot write {}: {error}", path.display());
                    Toasts::post(
                        Toast::new(Outcome::Failed, "toast-settings-export-failed")
                            .detail(error.to_string()),
                        cx,
                    );
                }
            });
        }));
    }

    /// Asks for a settings file and replaces the current settings with it. A file that does not
    /// read as settings is refused with the line to fix.
    fn import_settings(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        self.config_task = Some(cx.spawn(async move |this, cx| {
            let path = match receiver.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Err(error)) => {
                    log::warn!("settings: cannot open the file dialog: {error:#}");
                    cx.update(|cx| Toasts::show(Outcome::Failed, "toast-file-dialog-failed", cx));
                    None
                }
                _ => None,
            };
            let Some(path) = path else { return };
            let read = cx
                .background_spawn(async move {
                    let size = std::fs::metadata(&path)?.len();
                    if size > MAX_IMPORT {
                        return Err(std::io::Error::other("the file is too large"));
                    }
                    std::fs::read(&path)
                })
                .await;
            this.update(cx, |this, cx| {
                let bytes = match read {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        Toasts::post(
                            Toast::new(Outcome::Failed, "toast-settings-import-failed")
                                .detail(error.to_string()),
                            cx,
                        );
                        return;
                    }
                };
                let text = String::from_utf8_lossy(&bytes).into_owned();
                let result = this
                    .settings
                    .update(cx, |settings, cx| settings.import_text(&text, cx));
                match result {
                    Ok(()) => Toasts::show(Outcome::Done, "toast-settings-imported", cx),
                    Err(line) => {
                        Toasts::post(
                            Toast::new(Outcome::Failed, "toast-settings-import-failed")
                                .detail(t!("toast-settings-import-line", line = line).to_string()),
                            cx,
                        );
                    }
                }
            })
            .ok();
        }));
    }
}

/// Two buttons side by side at the end of a row.
fn pair(first: Button, second: Button) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(first)
        .child(second)
        .into_any_element()
}

/// The names a search finds the rows by, so the file's settings show in a settings search.
pub(super) fn meta(slot: super::Slot) -> Option<(SharedString, SharedString)> {
    match slot {
        super::Slot::ConfigFile => Some((
            t!("settings-config-file"),
            t!("settings-config-file-detail"),
        )),
        super::Slot::ConfigTransfer => Some((
            t!("settings-config-backup"),
            t!("settings-config-backup-detail"),
        )),
        super::Slot::ConfigReset => Some((
            t!("settings-config-reset"),
            t!("settings-config-reset-detail"),
        )),
        _ => None,
    }
}
