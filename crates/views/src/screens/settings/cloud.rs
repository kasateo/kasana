//! The Kasana Cloud page and the first-launch step: sign in or create an account, the picture
//! and the storage of the settings. The form is a view of its own so the sign-in screen can show
//! it too.

use std::path::PathBuf;

use gpui::prelude::*;
use gpui::{
    AnyElement, Context, Entity, IntoElement, PathPromptOptions, Render, SharedString, Task,
    Window, div, px,
};
use i18n::t;
use state::{AppSettings, Cloud, Kasana, SessionState, Session};
use ui::{ActiveTheme as _, Avatar, Button, Switch, TabBar};

use super::Row;

pub(crate) struct CloudForm {
    cloud: Entity<Cloud>,
    settings: Entity<AppSettings>,
    session: Entity<Session>,
    /// Whether the form stands in the first-launch step rather than on the settings page.
    intro: bool,
    /// Whether the next press of the download button replaces the settings.
    armed: bool,
    pick_task: Option<Task<()>>,
}

impl CloudForm {
    pub(crate) fn new(intro: bool, cx: &mut Context<Self>) -> Self {
        let kasana = Kasana::global(cx);
        let cloud = kasana.cloud.clone();
        let settings = kasana.settings.clone();
        let session = kasana.session.clone();
        cx.observe(&cloud, |this, cloud, cx| {
            if this.intro && cloud.read(cx).signed_in() {
                this.settings
                    .update(cx, |settings, cx| settings.set_cloud_asked(true, cx));
            }
            cx.notify();
        })
        .detach();
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        Self {
            cloud,
            settings,
            session,
            intro,
            armed: false,
            pick_task: None,
        }
    }

    /// Asks for a picture and hands it to `then`.
    fn pick_picture(
        &mut self,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Context<Self>) + 'static,
    ) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        self.pick_task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| then(this, path, cx)).ok();
        }));
    }

    fn not_now(&mut self, cx: &mut Context<Self>) {
        self.settings
            .update(cx, |settings, cx| settings.set_cloud_asked(true, cx));
    }

    fn signed_out(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (busy, waiting, error) = {
            let cloud = self.cloud.read(cx);
            (cloud.busy(), cloud.waiting(), cloud.error())
        };
        let muted = cx.theme().muted_foreground;
        let mut buttons = div().flex().gap_2();
        buttons = match waiting {
            true => buttons.child(
                Button::new("cloud-cancel")
                    .small()
                    .outline()
                    .label(t!("cloud-cancel"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cloud.update(cx, |cloud, cx| cloud.cancel(cx))
                    })),
            ),
            false => buttons.child(
                Button::new("cloud-discord")
                    .small()
                    .label(t!("cloud-discord"))
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cloud.update(cx, |cloud, cx| cloud.begin_discord(cx))
                    })),
            ),
        };
        if self.intro && !waiting {
            buttons = buttons.child(
                Button::new("cloud-not-now")
                    .small()
                    .ghost()
                    .label(t!("cloud-not-now"))
                    .on_click(cx.listener(|this, _, _, cx| this.not_now(cx))),
            );
        }
        let status = match (waiting, error) {
            (true, _) => t!("cloud-waiting"),
            (false, Some(error)) => i18n::lookup(error.key(), None),
            _ => SharedString::default(),
        };
        div()
            .flex()
            .flex_col()
            .when(self.intro, |this| {
                this.gap_2()
                    .child(div().text_sm().text_color(muted).child(t!("cloud-intro")))
            })
            .child(Row::new(status, buttons))
            .into_any_element()
    }

    fn signed_in(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (username, usage, programs, avatar, busy, newer, error) = {
            let cloud = self.cloud.read(cx);
            (
                cloud.username().unwrap_or_default().to_owned(),
                cloud.usage(),
                cloud.programs().iter().map(|program| program.name()).collect::<Vec<_>>().join(", "),
                cloud.avatar(),
                cloud.busy(),
                cloud.newer(),
                cloud.error(),
            )
        };
        let auto = self.settings.read(cx).cloud_auto_sync();
        let top = self.settings.read(cx).top_avatar().to_owned();
        let provider = match self.session.read(cx).state() {
            SessionState::SignedIn(profile) => profile.avatar.is_some(),
            _ => false,
        };
        let theme = cx.theme();
        let (primary, track, muted) = (theme.primary, theme.muted, theme.muted_foreground);

        let who = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                Avatar::new(avatar.clone())
                    .size(px(40.))
                    .fallback("icons/circle-user-round.svg"),
            )
            .child(
                Button::new("cloud-sign-out")
                    .small()
                    .outline()
                    .label(t!("cloud-sign-out"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cloud.update(cx, |cloud, cx| cloud.sign_out(cx))
                    })),
            );

        let usage_row = usage.map(|usage| {
            let fraction = match usage.limit {
                0 => 0.,
                limit => (usage.bytes as f32 / limit as f32).clamp(0., 1.),
            };
            let (used, limit) = (size(usage.bytes), size(usage.limit));
            Row::new(
                t!("cloud-usage", used = used.as_ref(), limit = limit.as_ref()),
                div()
                    .w(px(160.))
                    .h(px(6.))
                    .rounded_full()
                    .bg(track)
                    .child(
                        div()
                            .h_full()
                            .rounded_full()
                            .bg(primary)
                            .w(gpui::relative(fraction)),
                    ),
            )
        });

        let change = Button::new("cloud-avatar-change")
            .small()
            .outline()
            .label(t!("cloud-avatar-change"))
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| {
                this.pick_picture(cx, |this, path, cx| {
                    this.cloud.update(cx, |cloud, cx| cloud.set_avatar(path, cx));
                })
            }));
        let remove = Button::new("cloud-avatar-remove")
            .small()
            .outline()
            .label(t!("cloud-avatar-remove"))
            .disabled(busy || avatar.is_none())
            .on_click(cx.listener(|this, _, _, cx| {
                this.cloud.update(cx, |cloud, cx| cloud.remove_avatar(cx))
            }));

        let up = Button::new("cloud-upload")
            .small()
            .outline()
            .label(t!("cloud-sync-up"))
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| {
                this.cloud
                    .update(cx, |cloud, cx| cloud.upload_settings(cx))
            }));
        let armed = self.armed;
        let down = Button::new("cloud-download")
            .small()
            .outline()
            .label(match armed || newer {
                true => t!("cloud-sync-down-confirm"),
                false => t!("cloud-sync-down"),
            })
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| {
                if std::mem::replace(&mut this.armed, true) {
                    this.armed = false;
                    this.cloud
                        .update(cx, |cloud, cx| cloud.download_settings(cx));
                }
                cx.notify();
            }));

        let mut options = vec![("", t!("cloud-top-avatar-none")), ("cloud", t!("cloud-top-avatar-cloud"))];
        if provider {
            options.push(("provider", t!("cloud-top-avatar-provider")));
        }
        let chosen = match top.as_str() {
            "cloud" => "cloud",
            "provider" if provider => "provider",
            _ => "",
        };
        let choices = TabBar::segmented(
            "cloud-top-avatar",
            options,
            chosen,
            cx.listener(|this, source: &&'static str, _, cx| {
                let source = *source;
                this.settings
                    .update(cx, |settings, cx| settings.set_top_avatar(source, cx));
            }),
        )
        .flex_none();

        div()
            .flex()
            .flex_col()
            .child(Row::new(t!("cloud-signed-in-as", name = username), who))
            .children(usage_row)
            .when(!programs.is_empty(), |this| {
                this.child(
                    Row::new(
                        t!("cloud-programs"),
                        div().text_sm().text_color(muted).child(programs),
                    )
                    .detail(t!("cloud-programs-detail")),
                )
            })
            .child(Row::new(t!("cloud-avatar"), div().flex().gap_2().child(change).child(remove)))
            .child(Row::new(t!("cloud-sync"), div().flex().gap_2().child(up).child(down)).detail(
                match newer {
                    true => t!("cloud-newer"),
                    false => t!("cloud-sync-detail"),
                },
            ))
            .child(
                Row::switch(
                    t!("cloud-auto-sync"),
                    Switch::new("cloud-auto-sync", auto).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.settings
                                .update(cx, |settings, cx| settings.set_cloud_auto_sync(!auto, cx));
                        },
                    )),
                )
                .detail(t!("cloud-auto-sync-detail")),
            )
            .child(Row::tabs(t!("cloud-top-avatar"), choices))
            .when_some(error, |this, error| {
                this.child(
                    div()
                        .px_3()
                        .py_1()
                        .text_sm()
                        .text_color(muted)
                        .child(i18n::lookup(error.key(), None)),
                )
            })
            .into_any_element()
    }
}

/// A size in bytes as a short text in kilobytes or megabytes.
fn size(bytes: u64) -> SharedString {
    match bytes {
        0..=1023 => format!("{bytes} B").into(),
        1024..=1_048_575 => format!("{:.1} KB", bytes as f64 / 1024.).into(),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.).into(),
    }
}

impl Render for CloudForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.cloud.read(cx).signed_in() {
            true => self.signed_in(cx),
            false => self.signed_out(cx),
        }
    }
}
