//! Updates tab: update check and install, what's new, and all earlier releases.

use gpui_kit::component::accordion::Accordion;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Theme, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{App, UpdateStatus, card, description, heading, section_title};
use crate::update;

impl App {
    pub(super) fn render_updates_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        v_flex()
            .id("updates")
            .size_full()
            .overflow_y_scroll()
            .p_4()
            .child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .max_w(px(760.))
                    .mx_auto()
                    .gap_4()
                    .child(section_title("Updates", &theme))
                    .child(self.render_updates(&theme, cx))
                    .child(self.render_whats_new(&theme))
                    .child(self.render_all_releases(&theme, cx)),
            )
    }

    /// Notes of the installed version, from the embedded CHANGELOG.md.
    fn render_whats_new(&self, theme: &Theme) -> impl IntoElement {
        let current = update::current_version().to_string();
        let entry = self.changelog.iter().find(|e| e.version == current);
        card(theme)
            .child(heading(&format!("What's new in {current}")))
            .map(|d| match entry {
                Some(entry) => d
                    .when_some(entry.date.clone(), |d, date| {
                        d.child(description(&format!("Released {date}"), theme))
                    })
                    .child(markdown("whats-new", &entry.notes)),
                None => d.child(description("No changelog for this version.", theme)),
            })
    }

    /// Every release in the embedded changelog, collapsed.
    fn render_all_releases(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let mut accordion = Accordion::new("all-releases")
            .multiple(true)
            .on_toggle_click(cx.listener(|this, open: &[usize], _, cx| {
                this.open_releases = open.to_vec();
                cx.notify();
            }));
        for (i, entry) in self.changelog.iter().enumerate() {
            let title = match &entry.date {
                Some(date) => format!("{}  ·  {date}", entry.version),
                None => entry.version.clone(),
            };
            let notes = entry.notes.clone();
            accordion = accordion.item(|item| {
                item.title(div().font_weight(FontWeight::MEDIUM).child(title))
                    .open(self.open_releases.contains(&i))
                    .child(markdown(SharedString::from(format!("release-{i}")), &notes))
            });
        }
        card(theme).child(heading("All releases")).child(accordion)
    }

    fn render_updates(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let current = update::current_version();
        let checking = matches!(self.update, UpdateStatus::Checking);
        let (status, color): (String, Hsla) = match &self.update {
            UpdateStatus::Idle => (
                format!("You have version {current}."),
                theme.muted_foreground,
            ),
            UpdateStatus::Checking => ("Checking for updates…".into(), theme.muted_foreground),
            UpdateStatus::UpToDate => (
                format!("Version {current} is the latest version."),
                theme.muted_foreground,
            ),
            UpdateStatus::Available(r) => (
                format!("Version {} is available (you have {current}).", r.version),
                theme.foreground,
            ),
            UpdateStatus::Installing(r) => (
                format!("Downloading and installing version {}…", r.version),
                theme.foreground,
            ),
            UpdateStatus::Installed { release, .. } => (
                format!(
                    "Version {} is installed. Restart to use it; running dummies will be stopped.",
                    release.version
                ),
                theme.success,
            ),
            UpdateStatus::Failed(err) => (format!("Update failed: {err}"), theme.danger),
        };

        let mut buttons = h_flex().flex_wrap().gap_2();
        match &self.update {
            UpdateStatus::Available(release) => {
                let url = release.url.clone();
                buttons = buttons
                    .when(update::can_install(), |b| {
                        b.child(
                            Button::new("install-update")
                                .primary()
                                .compact()
                                .label(format!("Download and install {}", release.version))
                                .on_click(cx.listener(|this, _, _, cx| this.install_update(cx))),
                        )
                    })
                    .child(
                        Button::new("release-notes")
                            .outline()
                            .compact()
                            .label("Release notes")
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    );
            }
            UpdateStatus::Installing(_) => {
                buttons = buttons.child(
                    Button::new("installing")
                        .primary()
                        .compact()
                        .label("Installing…")
                        .loading(true)
                        .disabled(true),
                );
            }
            UpdateStatus::Installed { .. } => {
                buttons = buttons.child(
                    Button::new("restart")
                        .primary()
                        .compact()
                        .label("Restart now")
                        .on_click(cx.listener(|this, _, _, cx| this.restart_after_update(cx))),
                );
            }
            _ => {
                buttons = buttons.child(
                    Button::new("check-updates")
                        .outline()
                        .compact()
                        .label("Check for updates")
                        .loading(checking)
                        .disabled(checking)
                        .on_click(cx.listener(|this, _, _, cx| this.check_updates(true, cx))),
                );
            }
        }

        card(theme)
            .child(heading("Updates"))
            .child(description(
                "The app checks GitHub for a new release at startup. Updates are only installed when you click.",
                theme,
            ))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .whitespace_normal()
                    .text_sm()
                    .text_color(color)
                    .child(status),
            )
            .when_some(
                match &self.update {
                    UpdateStatus::Available(r) if !r.notes.trim().is_empty() => {
                        Some(r.notes.clone())
                    }
                    _ => None,
                },
                |d, notes| {
                    d.child(
                        div()
                            .p_3()
                            .rounded_md()
                            .bg(theme.muted)
                            .child(markdown("update-notes", &notes)),
                    )
                },
            )
            .when(!update::can_install(), |d| {
                d.child(description(
                    "This is a development build: it can check for updates but not install them.",
                    theme,
                ))
            })
            .child(buttons)
    }
}

fn markdown(id: impl Into<ElementId>, text: &str) -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .text_sm()
        .child(TextView::markdown(id, text.to_string()).selectable(true))
}
