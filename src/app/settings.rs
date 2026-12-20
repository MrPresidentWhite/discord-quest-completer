//! Settings tab.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Theme, h_flex, v_flex};
use gpui_kit::*;

use super::{App, card, games_dir_label, section_title};
use crate::storage::{ListSource, ThemeChoice};
use crate::{dummy, paths, theme};

const ORIGINAL_REPO: &str = "https://github.com/markterence/discord-quest-completer";

impl App {
    pub(super) fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        v_flex()
            .id("settings")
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
                    .child(section_title("Settings", &theme))
                    .child(self.render_appearance(&theme, cx))
                    .child(self.render_list_source(&theme, cx))
                    .child(self.render_dummies(&theme, cx))
                    .child(render_about(&theme)),
            )
    }

    fn render_appearance(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.state.settings.theme;
        let options = [
            (ThemeChoice::System, "System"),
            (ThemeChoice::Light, "Light"),
            (ThemeChoice::Dark, "Dark"),
        ]
        .map(|(choice, label)| {
            let button = Button::new(label).label(label).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.state.settings.theme = choice;
                    this.state.save();
                    theme::apply(choice, Some(window), cx);
                    log::info!("theme set to {label}");
                    cx.notify();
                },
            ));
            if choice == current {
                button.primary()
            } else {
                button.outline()
            }
        });

        card(theme)
            .child(heading("Appearance"))
            .child(description(
                "System follows your desktop's light or dark mode.",
                theme,
            ))
            .child(h_flex().gap_2().children(options))
    }

    fn render_list_source(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.state.settings.list_source;
        let option = |source: ListSource,
                      title: &'static str,
                      text: &'static str,
                      cx: &mut Context<Self>| {
            let selected = source == current;
            h_flex()
                .id(title)
                .w_full()
                .gap_3()
                .items_start()
                .p_3()
                .rounded_md()
                .border_1()
                .border_color(if selected { theme.ring } else { theme.border })
                .bg(if selected {
                    theme.accent
                } else {
                    theme.group_box
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.state.settings.list_source != source {
                        this.state.settings.list_source = source;
                        this.state.save();
                        log::info!("game list source set to {title}");
                        this.load_list(cx);
                    }
                }))
                .child(radio_dot(selected, theme))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(description(text, theme)),
                )
        };

        card(theme)
            .child(heading("Game list source"))
            .child(description(
                "Where the list of detectable games is downloaded from. If it fails, the other source is tried, then the cached copy.",
                theme,
            ))
            .child(option(
                ListSource::Discord,
                "Fetch directly from Discord",
                "Most up to date. Discord may notice requests to this endpoint coming from outside its client; this is only a precaution, it is not known how Discord monitors them.",
                cx,
            ))
            .child(option(
                ListSource::Mirror,
                "Fetch from mirror",
                "A copy of Discord's list on GitHub Pages, refreshed daily (this project's mirror, then the original project's). Avoids requests from your computer to Discord.",
                cx,
            ))
            .child(
                h_flex().child(
                    Button::new("clear-cache")
                        .outline()
                        .compact()
                        .label("Clear cache")
                        .on_click(cx.listener(|this, _, _, cx| {
                            match paths::clear_cache() {
                                Ok(()) => log::info!("cache cleared"),
                                Err(err) => log::error!("could not clear the cache: {err}"),
                            }
                            this.icons.clear();
                            this.icons_requested.clear();
                            this.load_list(cx);
                        })),
                ),
            )
    }

    fn render_dummies(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.dispatcher.running_count();
        card(theme)
            .child(heading("Dummy games"))
            .child(description(
                "The tiny programs that pretend to be your games. They are created on Play and can be deleted at any time.",
                theme,
            ))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(theme.muted)
                    .text_sm()
                    .font_family(theme.mono_font_family.clone())
                    .truncate()
                    .child(games_dir_label()),
            )
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("open-games-dir")
                            .outline()
                            .compact()
                            .label("Open folder")
                            .on_click(|_, _, cx| {
                                let dir = paths::games_dir();
                                let _ = std::fs::create_dir_all(&dir);
                                cx.open_with_system(&dir);
                            }),
                    )
                    .child(
                        Button::new("delete-dummies")
                            .danger()
                            .compact()
                            .label(if running > 0 {
                                format!("Stop {running} and delete all dummies")
                            } else {
                                "Delete all dummies".to_string()
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dispatcher.stop_all();
                                match dummy::delete_all() {
                                    Ok(()) => log::info!("deleted all dummies"),
                                    Err(err) => log::error!("could not delete the dummies: {err}"),
                                }
                                cx.notify();
                            })),
                    ),
            )
    }
}

fn render_about(theme: &Theme) -> impl IntoElement {
    card(theme)
        .child(heading("About"))
        .child(description(
            &format!(
                "Discord Quest Completer {} for Linux and Windows. Based on the original project by Mark Terence Tiglao (MIT License).",
                release_tag()
            ),
            theme,
        ))
        .child(
            h_flex().child(
                Button::new("original-repo")
                    .link()
                    .label("Original project on GitHub")
                    .on_click(|_, _, cx| cx.open_url(ORIGINAL_REPO)),
            ),
        )
}

/// The version as the release tag shows it: Cargo's `26.12.20` is `2026.12.20`.
fn release_tag() -> String {
    format!(
        "20{}.{:0>2}.{:0>2}",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    )
}

fn heading(text: &str) -> impl IntoElement {
    div()
        .text_lg()
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.to_string())
}

fn description(text: &str, theme: &Theme) -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .whitespace_normal()
        .text_sm()
        .text_color(theme.muted_foreground)
        .child(text.to_string())
}

fn radio_dot(selected: bool, theme: &Theme) -> impl IntoElement {
    div()
        .mt_1()
        .size_4()
        .flex_none()
        .rounded_full()
        .border_2()
        .border_color(if selected { theme.primary } else { theme.input })
        .flex()
        .items_center()
        .justify_center()
        .child(div().size_2().rounded_full().bg(if selected {
            theme.primary
        } else {
            transparent_black()
        }))
}
