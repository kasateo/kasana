//! Reading and changing the fullscreen layout, the `fullscreen` scope of `[freeform]` in
//! `settings.toml`. Added in this fork.

use gpui::Context;

use super::AppSettings;
use crate::FullscreenLayout;
use crate::freeform::Layout;
use crate::fullscreen_layout::SCOPE;

impl AppSettings {
    /// Where each widget of the fullscreen shell stands.
    pub fn fullscreen_layout(&self) -> FullscreenLayout {
        FullscreenLayout(self.free_layout(SCOPE))
    }

    /// Changes the fullscreen layout with `change` and saves it.
    pub fn edit_fullscreen_layout(
        &mut self,
        change: impl FnOnce(&mut Layout),
        cx: &mut Context<Self>,
    ) {
        self.edit_freeform(SCOPE, change, cx);
    }

    /// Puts every fullscreen widget back where the stock layout has it. Presets stay.
    pub fn reset_fullscreen_layout(&mut self, cx: &mut Context<Self>) {
        self.reset_freeform(SCOPE, cx);
    }
}
