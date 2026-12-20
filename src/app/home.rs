//! Home tab: search Discord's game list and run dummies for your games.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{App, ListStatus, card, section_title};
use crate::dispatcher::Key;

impl App {
    pub(super) fn render_home(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .size_full()
            .child(self.render_search(cx))
            .child(self.render_my_games(cx))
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
        let rows: Vec<AnyElement> = executables
            .iter()
            .map(|exe| {
                let key = Key {
                    app_id: game.id.clone(),
                    exe: exe.name.clone(),
                };
                let running = self.dispatcher.is_running(&key);
                let title = game.name.clone();
                h_flex()
                    .gap_2()
                    .child(div().size_2().rounded_full().bg(if running {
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
                            .child(exe.name.clone()),
                    )
                    .when(exe.is_launcher, |d| {
                        d.child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("launcher"),
                        )
                    })
                    .child({
                        let button = Button::new(SharedString::from(format!(
                            "toggle-{}-{}",
                            game.id, exe.name
                        )))
                        .compact()
                        .label(if running { "Stop" } else { "Play" })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle(key.clone(), title.clone(), cx)
                        }));
                        if running {
                            button.danger()
                        } else {
                            button.primary()
                        }
                    })
                    .into_any_element()
            })
            .collect();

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
            .when(rows.is_empty(), |d| {
                d.child(
                    div()
                        .text_sm()
                        .text_color(theme.warning)
                        .child("Discord lists no executable for this game, so it cannot be simulated."),
                )
            })
            .children(rows)
    }
}
