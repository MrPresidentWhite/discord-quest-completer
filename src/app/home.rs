//! Home tab: search Discord's game list and run dummies for your games.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{App, ListStatus, card, section_title};
use crate::dispatcher::Key;
use crate::gamelist::Game;

impl App {
    pub(super) fn render_home(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .when(!self.state.settings.risk_notice_dismissed, |d| {
                d.child(self.render_risk_notice(cx))
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.render_search(cx))
                    .child(self.render_my_games(cx)),
            )
    }

    fn render_risk_notice(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        h_flex()
            .mx_4()
            .mt_4()
            .gap_3()
            .px_4()
            .py_3()
            .rounded_lg()
            .border_1()
            .border_color(theme.warning)
            .bg(theme.warning.opacity(0.12))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .child("Use at your own risk: Discord has started to detect simulated games for some quests. Users report warnings and a two-week quest ban. Completing quests this way is against Discord's Terms of Service."),
            )
            .child(
                Button::new("dismiss-risk")
                    .compact()
                    .outline()
                    .label("Got it")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.settings.risk_notice_dismissed = true;
                        this.state.save();
                        cx.notify();
                    })),
            )
    }

    fn render_search(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let rows = match &self.list {
            ListStatus::Ready(list) => {
                self.results
                    .iter()
                    .map(|&i| {
                        let game = &list.games[i];
                        let added = self.state.games.contains(&game.id);
                        let id = game.id.clone();
                        h_flex()
                            .id(SharedString::from(format!("result-{}", game.id)))
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .hover(|s| s.bg(theme.list_hover))
                            .child(div().flex_1().min_w_0().truncate().child(game.name.clone()))
                            .child(
                                Button::new(SharedString::from(format!("add-{}", game.id)))
                                    .compact()
                                    .when(!added, |b| b.primary())
                                    .label(if added { "Added" } else { "Add" })
                                    .disabled(added)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.add_game(id.clone(), cx)
                                    })),
                            )
                            .into_any_element()
                    })
                    .collect::<Vec<_>>()
            }
            _ => Vec::new(),
        };
        let hint = match &self.list {
            ListStatus::Loading => "Loading Discord's game list…".to_string(),
            ListStatus::Failed(err) => format!("Could not load the game list: {err}"),
            ListStatus::Ready(_) if self.search.read(cx).value().trim().is_empty() => {
                "Type to search Discord's list of detectable games.".to_string()
            }
            ListStatus::Ready(_) => "No games found.".to_string(),
        };

        v_flex()
            .w(relative(0.4))
            .min_w(px(280.))
            .h_full()
            .gap_3()
            .p_4()
            .child(section_title("Find a game", &theme))
            .child(Input::new(&self.search).cleanable(true))
            .child(
                div()
                    .id("results")
                    .flex_1()
                    .p_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.group_box)
                    .shadow_md()
                    .overflow_y_scroll()
                    .when(rows.is_empty(), |d| {
                        d.child(
                            div()
                                .p_2()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(hint),
                        )
                    })
                    .children(rows),
            )
    }

    fn render_my_games(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let cards: Vec<AnyElement> = self
            .state
            .games
            .iter()
            .map(|id| self.render_game_card(id, cx).into_any_element())
            .collect();

        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_3()
            .p_4()
            .child(section_title(
                &format!("My games ({})", self.state.games.len()),
                &theme,
            ))
            .child(
                v_flex()
                    .id("my-games")
                    .flex_1()
                    .gap_3()
                    .overflow_y_scroll()
                    .when(cards.is_empty(), |d| {
                        d.child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child("Add a game from the search on the left, then press Play."),
                        )
                    })
                    .children(cards),
            )
    }

    fn render_game_card(&self, id: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let remove_id = id.to_string();
        let remove = Button::new(SharedString::from(format!("remove-{id}")))
            .ghost()
            .compact()
            .label("Remove")
            .on_click(cx.listener(move |this, _, _, cx| this.remove_game(&remove_id, cx)));

        let Some(game) = self.game(id) else {
            let text = match self.list {
                ListStatus::Loading => format!("Game {id} (loading…)"),
                _ => format!("Game {id} is no longer in Discord's list"),
            };
            return card(&theme).child(
                h_flex()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(theme.muted_foreground)
                            .child(text),
                    )
                    .child(remove),
            );
        };

        let (executables, fallback) = game.launchable_executables();
        let custom = self
            .state
            .custom_executables
            .get(&game.id)
            .cloned()
            .unwrap_or_default();
        let mut rows: Vec<AnyElement> = executables
            .iter()
            .map(|exe| {
                let tag = exe.is_launcher.then_some("launcher");
                self.render_exe_row(game, &exe.name, tag, None, cx)
                    .into_any_element()
            })
            .collect();
        rows.extend(custom.iter().map(|name| {
            let remove = {
                let (id, name) = (game.id.clone(), name.clone());
                Button::new(SharedString::from(format!("rm-exe-{}-{}", game.id, name)))
                    .ghost()
                    .compact()
                    .label("×")
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.remove_custom_exe(&id, &name, cx)),
                    )
            };
            self.render_exe_row(game, name, Some("custom"), Some(remove), cx)
                .into_any_element()
        }));
        let has_discord_exes = !executables.is_empty();
        let adding = self.adding_exe_for.as_deref() == Some(game.id.as_str());
        let add_exe: AnyElement = if adding {
            h_flex()
                .gap_2()
                .child(div().flex_1().min_w_0().child(Input::new(&self.exe_input)))
                .child(
                    Button::new("save-exe")
                        .primary()
                        .compact()
                        .label("Add")
                        .on_click(
                            cx.listener(|this, _, window, cx| this.submit_custom_exe(window, cx)),
                        ),
                )
                .child(
                    Button::new("cancel-exe")
                        .ghost()
                        .compact()
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.adding_exe_for = None;
                            cx.notify();
                        })),
                )
                .into_any_element()
        } else {
            let id = game.id.clone();
            h_flex()
                .child(
                    Button::new(SharedString::from(format!("add-exe-{}", game.id)))
                        .ghost()
                        .compact()
                        .label("+ Add executable")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.start_adding_exe(id.clone(), window, cx)
                        })),
                )
                .into_any_element()
        };

        let icon = match self.icons.get(&game.id) {
            Some(image) => img(image.clone()).size_10().rounded_md().into_any_element(),
            None => div()
                .size_10()
                .rounded_md()
                .bg(theme.accent)
                .text_color(theme.accent_foreground)
                .flex()
                .items_center()
                .justify_center()
                .font_weight(FontWeight::BOLD)
                .child(game.name.chars().next().unwrap_or('?').to_string())
                .into_any_element(),
        };

        card(&theme)
            .child(
                h_flex()
                    .gap_3()
                    .child(icon)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(game.name.clone()),
                    )
                    .child(remove),
            )
            .when(fallback, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child("No Linux executable registered, using the Windows name (works with Discord on Linux)."),
                )
            })
            .when(!has_discord_exes, |d| {
                d.child(
                    div()
                        .text_sm()
                        .text_color(theme.warning)
                        .child("Discord lists no executable for this game. If you know the game's real executable name, add it below. Note that Discord detects many newer quest games differently, so a dummy may not count."),
                )
            })
            .children(rows)
            .child(add_exe)
    }

    /// One executable with its status dot, name, optional tag and Play/Stop.
    fn render_exe_row(
        &self,
        game: &Game,
        name: &str,
        tag: Option<&'static str>,
        extra: Option<Button>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let key = Key {
            app_id: game.id.clone(),
            exe: name.to_string(),
        };
        let running = self.dispatcher.is_running(&key);
        let title = game.name.clone();
        let toggle = Button::new(SharedString::from(format!("toggle-{}-{name}", game.id)))
            .compact()
            .label(if running { "Stop" } else { "Play" })
            .on_click(
                cx.listener(move |this, _, _, cx| this.toggle(key.clone(), title.clone(), cx)),
            );
        h_flex()
            .gap_2()
            .child(div().size_2().flex_none().rounded_full().bg(if running {
                theme.success
            } else {
                theme.muted_foreground.opacity(0.4)
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_family(theme.mono_font_family.clone())
                    .child(name.to_string()),
            )
            .when_some(tag, |d, tag| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(tag),
                )
            })
            .when_some(extra, |d, button| d.child(button))
            .child(if running {
                toggle.danger()
            } else {
                toggle.primary()
            })
    }
}
