//! The main window.

use std::time::{Duration, SystemTime};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::dispatcher::{Dispatcher, Key};
use crate::gamelist::{Game, GameList, Source};
use crate::paths;
use crate::storage::State;

const SEARCH_LIMIT: usize = 100;
const REAP_INTERVAL: Duration = Duration::from_secs(1);

enum ListStatus {
    Loading,
    Ready(GameList),
    Failed(String),
}

pub struct App {
    list: ListStatus,
    state: State,
    dispatcher: Dispatcher,
    search: Entity<InputState>,
    results: Vec<usize>,
    error: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

impl App {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search games…"));
        let subscription =
            cx.subscribe_in(&search, window, |this, _, event: &InputEvent, _, cx| {
                if let InputEvent::Change = event {
                    this.update_results(cx);
                }
            });

        let mut app = Self {
            list: ListStatus::Loading,
            state: State::load(),
            dispatcher: Dispatcher::default(),
            search,
            results: Vec::new(),
            error: None,
            _subscriptions: vec![subscription],
        };
        app.load_list(cx);
        app.watch_processes(cx);

        cx.on_app_quit(|this, _| {
            this.dispatcher.stop_all();
            async {}
        })
        .detach();
        app
    }

    fn load_list(&mut self, cx: &mut Context<Self>) {
        self.list = ListStatus::Loading;
        cx.notify();
        let task = cx.background_spawn(async { GameList::load() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.list = match result {
                    Ok(list) => ListStatus::Ready(list),
                    Err(err) => ListStatus::Failed(format!("{err:#}")),
                };
                this.update_results(cx);
            })
        })
        .detach();
    }

    /// Notice dummies that were closed from outside the app.
    fn watch_processes(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REAP_INTERVAL).await;
                let alive = this.update(cx, |this, cx| {
                    if !this.dispatcher.reap_exited().is_empty() {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn update_results(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).value();
        self.results = match &self.list {
            ListStatus::Ready(list) => list.search(&query, SEARCH_LIMIT),
            _ => Vec::new(),
        };
        cx.notify();
    }

    fn add_game(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.state.games.contains(&id) {
            self.state.games.push(id);
            self.state.save();
            cx.notify();
        }
    }

    fn remove_game(&mut self, id: &str, cx: &mut Context<Self>) {
        let keys: Vec<Key> = self
            .game(id)
            .map(|g| {
                g.executables
                    .iter()
                    .map(|e| Key {
                        app_id: id.to_string(),
                        exe: e.name.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        for key in keys {
            let _ = self.dispatcher.stop(&key);
        }
        self.state.games.retain(|g| g != id);
        self.state.save();
        cx.notify();
    }

    fn toggle(&mut self, key: Key, title: String, cx: &mut Context<Self>) {
        let result = if self.dispatcher.is_running(&key) {
            self.dispatcher.stop(&key)
        } else {
            self.dispatcher.launch(key, &title)
        };
        self.error = result.err().map(|err| format!("{err:#}").into());
        cx.notify();
    }

    fn game(&self, id: &str) -> Option<&Game> {
        match &self.list {
            ListStatus::Ready(list) => list.find(id),
            _ => None,
        }
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let status: SharedString = match &self.list {
            ListStatus::Loading => "Loading game list from Discord…".into(),
            ListStatus::Failed(err) => format!("Could not load game list: {err}").into(),
            ListStatus::Ready(list) => {
                let source = match list.source {
                    Source::Discord => "from Discord".to_string(),
                    Source::Cache => format!("cached, {}", age(list.updated)),
                };
                format!("{} detectable games ({source})", list.games.len()).into()
            }
        };
        let loading = matches!(self.list, ListStatus::Loading);

        h_flex()
            .gap_3()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Discord Quest Completer"),
            )
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(status),
            )
            .child(
                Button::new("reload")
                    .ghost()
                    .label("Reload list")
                    .loading(loading)
                    .disabled(loading)
                    .on_click(cx.listener(|this, _, _, cx| this.load_list(cx))),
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
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .hover(|s| s.bg(theme.list_hover))
                            .child(div().flex_1().truncate().child(game.name.clone()))
                            .child(
                                Button::new(SharedString::from(format!("add-{}", game.id)))
                                    .compact()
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
        let empty_hint = if self.search.read(cx).value().trim().is_empty() {
            "Type to search Discord's list of detectable games."
        } else {
            "No games found."
        };

        v_flex()
            .w(relative(0.4))
            .h_full()
            .gap_2()
            .p_3()
            .border_r_1()
            .border_color(theme.border)
            .child(Input::new(&self.search).cleanable(true))
            .child(
                div()
                    .id("results")
                    .flex_1()
                    .overflow_y_scroll()
                    .when(rows.is_empty(), |d| {
                        d.child(
                            div()
                                .p_2()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(empty_hint),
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
            .h_full()
            .gap_2()
            .p_3()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("My games ({})", self.state.games.len())),
            )
            .child(
                v_flex()
                    .id("my-games")
                    .flex_1()
                    .gap_2()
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

        let card = v_flex()
            .gap_1()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary);

        let Some(game) = self.game(id) else {
            let text = match self.list {
                ListStatus::Loading => format!("Game {id} (loading…)"),
                _ => format!("Game {id} is no longer in Discord's list"),
            };
            return card.child(
                h_flex()
                    .child(
                        div()
                            .flex_1()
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
                        theme.muted
                    }))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_sm()
                            .font_family("monospace")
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

        card.child(
            h_flex()
                .gap_2()
                .child(div().flex_1().font_weight(FontWeight::MEDIUM).child(game.name.clone()))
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

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        h_flex()
            .gap_3()
            .px_4()
            .py_2()
            .border_t_1()
            .border_color(theme.border)
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(format!("{} running", self.dispatcher.running_count()))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .child(format!("Dummies in {}", paths::games_dir().display())),
            )
            .when_some(self.error.clone(), |d, err| {
                d.child(div().text_color(theme.danger).truncate().child(err))
            })
    }
}

impl Render for App {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(self.render_header(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.render_search(cx))
                    .child(self.render_my_games(cx)),
            )
            .child(self.render_footer(cx))
    }
}

fn age(time: SystemTime) -> String {
    let secs = SystemTime::now()
        .duration_since(time)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match secs {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", secs / 60),
        3600..86400 => format!("{} h ago", secs / 3600),
        _ => format!("{} days ago", secs / 86400),
    }
}
