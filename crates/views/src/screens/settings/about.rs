use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, SharedString, Window, div, img, rgb};
use i18n::t;
use state::{Channel, UpdateState};
use ui::{ActiveTheme as _, Avatar, Button, Glowing as _, Label, Switch, Text};

use super::rows::Row;
use super::{Group, SettingsView, Slot};
use crate::shared::format::relative_stamp;
use crate::shared::row_button::RowButton as _;

/// How large the app icon stands, in covers.
const MARK_TILE: f32 = 0.5;
/// The chosen app icon, which the binary's asset source registers as `brand/<id>.svg`.
fn app_icon(icon: state::AppIcon) -> SharedString {
    format!("brand/{}.svg", icon.id()).into()
}
/// How large the author's avatar draws, as a share of a list thumbnail.
const AVATAR: f32 = 1.2;
/// The pink red of the author's name, a colour of his own that no theme sets.
const AUTHOR_COLOR: u32 = 0xf0506e;
const LICENSE_URL: &str = "https://www.gnu.org/licenses/gpl-3.0.html";
const SOURCE_URL: &str = "https://github.com/kasateo/kasana";
/// Where the project Kasana continues lives, which the credit line at the bottom opens.
const ORIGIN_URL: &str = "https://github.com/sonorahq/sonora";
/// Kasana's Discord server, a muted link above the origin line.
const DISCORD_URL: &str = "https://discord.gg/vsRY7ABUDN";

impl SettingsView {
    pub(super) fn about_groups(&self) -> Vec<Group> {
        let itself = state::updates_itself()
            .then_some([Slot::AutoUpdate, Slot::Channel])
            .into_iter()
            .flatten();
        vec![
            Group::new("settings-group-updates")
                .rows([Slot::Version, Slot::Updates].into_iter().chain(itself)),
            Group::new("settings-group-privacy").rows([Slot::UsagePing]),
            Group::new("settings-group-project").rows([Slot::Log, Slot::License, Slot::Source]),
        ]
    }

    /// The version row: the build running, which for a nightly also names its commit, what
    /// the last look for updates found, and the button that looks again now.
    pub(super) fn version_row(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let version: SharedString = match state::commit() {
            Some(commit) => t!(
                "settings-version-commit",
                version = state::version(),
                commit = commit
            ),
            None => state::version().into(),
        };
        let updates = self.updates.read(cx);
        let checking = updates.checking();
        let status = match (updates.state(), checking) {
            (_, true) => t!("settings-update-status-checking"),
            (UpdateState::Offered(release), false) => t!(
                "settings-update-status-found",
                version = release.version.as_str()
            ),
            (UpdateState::Ready(release), false) => t!(
                "settings-update-status-ready",
                version = release.version.as_str()
            ),
            (UpdateState::Fetching(release), false) => {
                t!("update-downloading", name = release.version.as_str())
            }
            (UpdateState::Failed, false) => t!("update-failed"),
            (UpdateState::Quiet, false) if !updates.can_check() => {
                t!("settings-update-status-managed")
            }
            (UpdateState::Quiet, false) if updates.check_failed() => {
                t!("settings-update-status-failed")
            }
            (UpdateState::Quiet, false) if updates.found().is_some() => t!(
                "settings-update-status-found",
                version = updates.found().unwrap_or_default()
            ),
            (UpdateState::Quiet, false) => match updates.checked_at() {
                Some(at) => {
                    let when = relative_stamp(Some(at));
                    t!("settings-update-status-latest", when = when.as_ref())
                }
                None => t!("settings-update-status-never"),
            },
        };
        let can_check = updates.can_check()
            && !matches!(
                updates.state(),
                UpdateState::Fetching(_) | UpdateState::Ready(_)
            );

        let turn = {
            let mut spin = self.update_spin.borrow_mut();
            match checking {
                true => spin.start(),
                false => spin.stop(),
            }
            spin.turn(window, cx)
        };
        let check = Button::new("check-updates-now")
            .outline()
            .small()
            .icon("icons/refresh-cw.svg")
            .turned(turn)
            .label(t!("settings-check-updates"))
            .disabled(checking || !can_check)
            .on_click(cx.listener(|this, _, _, cx| {
                this.updates.update(cx, |updates, cx| updates.check(cx));
            }));

        Row::new(
            t!("settings-version-title", version = version.as_ref()),
            check.into_any_element(),
        )
        .status(status)
        .into_any_element()
    }

    pub(super) fn updates_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.settings.read(cx).check_updates();

        Row::switch(
            t!("settings-auto-check"),
            Switch::new("check-updates", on).on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_check_updates(!on, cx));
            })),
        )
        .into_any_element()
    }

    pub(super) fn usage_ping_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.settings.read(cx).usage_ping();

        Row::switch(
            t!("settings-usage-ping"),
            Switch::new("usage-ping", on).on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_usage_ping(!on, cx));
            })),
        )
        .into_any_element()
    }

    pub(super) fn auto_update_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.settings.read(cx).auto_update();

        Row::switch(
            t!("settings-auto-update"),
            Switch::new("auto-update", on).on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_auto_update(!on, cx));
            })),
        )
        .into_any_element()
    }

    pub(super) fn channel_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.settings.read(cx).update_channel();

        let choices = ui::TabBar::segmented(
            "update-channel",
            Channel::ALL.map(|channel| (channel, channel.label())),
            current,
            cx.listener(|this, channel: &Channel, _, cx| {
                let channel = *channel;
                this.settings
                    .update(cx, |settings, cx| settings.set_update_channel(channel, cx));
            }),
        )
        .flex_none();

        Row::tabs(t!("settings-update-channel"), choices).into_any_element()
    }

    /// The row that opens a copy of the current log file in whatever the system reads text
    /// with. It is disabled when the platform names no state or cache folder to log into.
    pub(super) fn log_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let path = state::log_file();

        Button::new("open-log")
            .label(t!("settings-log-open"))
            .outward(cx)
            .disabled(path.is_none())
            .on_click(move |_, _, _| {
                let Some(path) = &path else { return };
                if let Err(error) = snapshot(path).and_then(open::that_detached) {
                    log::warn!(
                        "settings: cannot open a copy of {}: {error}",
                        path.display()
                    );
                }
            })
            .into_any_element()
    }

    pub(super) fn license_row(&self, cx: &mut Context<Self>) -> AnyElement {
        Button::new("license")
            .label(t!("settings-license"))
            .detail(t!("settings-license-short"))
            .outward(cx)
            .on_click(|_, _, cx| cx.open_url(LICENSE_URL))
            .into_any_element()
    }

    pub(super) fn source_row(&self, cx: &mut Context<Self>) -> AnyElement {
        Button::new("source")
            .label(t!("settings-source"))
            .outward(cx)
            .on_click(|_, _, cx| cx.open_url(SOURCE_URL))
            .into_any_element()
    }

    /// Opens About with the app icon beside its name, aligned with the settings below, and the
    /// author at the far end: his picture and his name in his own colour. The icon is the one this platform shows, in its own colours whatever the theme.
    pub(super) fn mark(&self, cx: &mut Context<Self>) -> impl IntoElement {
        self.author.update(cx, |author, cx| author.want(cx));
        let avatar = self.author.read(cx).avatar();
        let theme = *cx.theme();
        let tile = theme.metrics.cover * MARK_TILE;

        let author = div()
            .id("about-author")
            .role(gpui::accesskit::Role::Link)
            .aria_label(t!("settings-author-link"))
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .px_2()
            .py_1()
            .rounded(theme.radius)
            .cursor_pointer()
            .on_click(|_, _, cx| cx.open_url(state::AUTHOR_SITE))
            .child(Avatar::new(Some(avatar)).size(theme.metrics.thumb * AVATAR))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .text_color(rgb(AUTHOR_COLOR))
                    .child("kasateo"),
            )
            .glowed(theme.secondary_hover);

        div()
            .flex()
            .items_center()
            .gap_5()
            .child(img(app_icon(self.settings.read(cx).app_icon())).size(tile).flex_none())
            .child(
                Label::new(t!("common-kasana"))
                    .title()
                    .heading("settings-about-name", 2),
            )
            .child(div().flex_1())
            .child(author)
    }

    pub(super) fn notice(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();

        div()
            .id("settings-notice")
            .role(gpui::accesskit::Role::Paragraph)
            .aria_label(t!("settings-notice"))
            .text_color(theme.muted_foreground)
            .text_size(theme.text(Text::Small))
            .child(t!("settings-notice"))
    }

    /// The one small muted line at the very bottom: Kasana continues Sonora. It opens the
    /// original project's page.
    pub(super) fn origin(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();

        div()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .id("settings-discord")
                    .role(gpui::accesskit::Role::Link)
                    .aria_label("Discord")
                    .px_2()
                    .py_1()
                    .rounded(theme.radius)
                    .cursor_pointer()
                    .text_color(theme.muted_foreground)
                    .text_size(theme.text(Text::Small))
                    .on_click(|_, _, cx| cx.open_url(DISCORD_URL))
                    .child("Discord")
                    .glowed(theme.secondary_hover),
            )
            .child(
                div()
                    .id("settings-origin")
                    .role(gpui::accesskit::Role::Link)
                    .aria_label(t!("settings-origin"))
                    .px_2()
                    .py_1()
                    .rounded(theme.radius)
                    .cursor_pointer()
                    .text_color(theme.muted_foreground)
                    .text_size(theme.text(Text::Small))
                    .on_click(|_, _, cx| cx.open_url(ORIGIN_URL))
                    .child(t!("settings-origin"))
                    .glowed(theme.secondary_hover),
            )
    }
}

/// Notepad on Windows refuses a file that Kasana still writes to, so the button opens a copy.
/// `File::open` shares write access, and `fs::copy` documents no share mode.
fn snapshot(log: &Path) -> io::Result<PathBuf> {
    let copy = log.with_file_name("kasana.copy.log");
    io::copy(&mut File::open(log)?, &mut File::create(&copy)?)?;
    Ok(copy)
}
