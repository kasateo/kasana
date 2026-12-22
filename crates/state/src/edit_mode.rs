//! The layout edit mode flag, shared by the workspace and the fullscreen shell.
//!
//! Custom. While it is on, every placeable element shows an edit chrome. It lives in a gpui
//! global, so any view reads it with [`EditMode::is_on`] and redraws on a change with
//! `cx.observe_global::<EditMode>(…)`. Nothing is persisted: Kasana always starts with it off.

use gpui::{App, Global};

/// Whether the layout edit mode is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditMode {
    on: bool,
}

impl Global for EditMode {}

impl EditMode {
    /// Whether edit mode is on. Off when nothing has turned it on yet.
    pub fn is_on(cx: &App) -> bool {
        cx.try_global::<Self>().is_some_and(|mode| mode.on)
    }

    /// Flips the mode and notifies every observer of the global.
    pub fn toggle(cx: &mut App) {
        let on = Self::is_on(cx);
        Self::set(!on, cx);
    }

    /// Sets the mode. Observers are only notified when the value changes.
    pub fn set(on: bool, cx: &mut App) {
        if cx.try_global::<Self>().is_some() && Self::is_on(cx) == on {
            return;
        }
        cx.set_global(Self { on });
    }
}
