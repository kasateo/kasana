//! Reading and changing the freeform layouts kept in `settings.toml` under `[freeform]`. Added
//! in this fork.

use gpui::Context;

use super::AppSettings;
use crate::freeform::{Freeform, Layout};

impl AppSettings {
    /// Every freeform layout, by scope.
    pub fn freeform(&self) -> &Freeform {
        &self.values.freeform
    }

    /// The freeform layout of `scope`, stock when never edited.
    pub fn free_layout(&self, scope: &str) -> Layout {
        self.values
            .freeform
            .layout(scope)
            .cloned()
            .unwrap_or_default()
    }

    /// Changes the freeform layout of `scope` with `change` and saves it.
    pub fn edit_freeform(
        &mut self,
        scope: &str,
        change: impl FnOnce(&mut Layout),
        cx: &mut Context<Self>,
    ) {
        let before = self.values.freeform.clone();
        self.values.freeform.edit(scope, change);
        if self.values.freeform != before {
            self.schedule_save(cx);
        }
    }

    /// Puts every widget of `scope` back in its stock place. Saved presets stay.
    pub fn reset_freeform(&mut self, scope: &str, cx: &mut Context<Self>) {
        self.edit_freeform(scope, Layout::reset, cx);
    }
}
