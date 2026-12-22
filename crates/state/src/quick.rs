//! The small dialogs a shortcut opens from anywhere in the app: jump to a time in the playing
//! track, and the list of every keyboard shortcut. Only one is open at a time, and the root
//! draws it over whichever shell is up.

use gpui::{App, AppContext as _, Context, Entity, Global};

/// Which quick dialog is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickDialog {
    /// Types a time such as `1:23` and seeks the playing track there.
    Jump,
    /// Lists every shortcut with the keys it has now.
    Shortcuts,
}

#[derive(Default)]
pub struct Quick {
    open: Option<QuickDialog>,
}

struct Shared(Entity<Quick>);

impl Global for Shared {}

impl Quick {
    /// The one entity every window shares, made on first use.
    pub fn shared(cx: &mut App) -> Entity<Self> {
        if let Some(shared) = cx.try_global::<Shared>() {
            return shared.0.clone();
        }
        let entity = cx.new(|_| Self::default());
        cx.set_global(Shared(entity.clone()));
        entity
    }

    pub fn open(&self) -> Option<QuickDialog> {
        self.open
    }

    /// Opens `dialog`, or closes it when it is the one already open, so a shortcut toggles.
    pub fn toggle(&mut self, dialog: QuickDialog, cx: &mut Context<Self>) {
        self.open = match self.open == Some(dialog) {
            true => None,
            false => Some(dialog),
        };
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.open.take().is_some() {
            cx.notify();
        }
    }
}
