//! The main window: header with tabs, the current page, and a status bar.

mod home;
mod logs;
mod settings;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Theme, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::dispatcher::{Dispatcher, Key};
use crate::gamelist::{Game, GameList};
use crate::storage::State;
use crate::{applog, icons, paths, theme};

const SEARCH_LIMIT: usize = 100;
const TICK: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Logs,
    Settings,
}

impl Page {
    const ALL: [Page; 3] = [Page::Home, Page::Logs, Page::Settings];

    fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Logs => "Logs",
            Page::Settings => "Settings",
        }
    }
}

enum ListStatus {
    Loading,
    Ready(GameList),
    Failed(String),
}

pub struct App {
    page: Page,
    list: ListStatus,
    state: State,
    dispatcher: Dispatcher,
    search: Entity<InputState>,
    results: Vec<usize>,
    /// Input for a custom executable name, shown on the card of `adding_exe_for`.
    exe_input: Entity<InputState>,
    adding_exe_for: Option<String>,
    error: Option<SharedString>,
    logo: Arc<Image>,
    icons: HashMap<String, Arc<Image>>,
    icons_requested: HashSet<String>,
    log_generation: u64,
    _subscriptions: Vec<Subscription>,
}

impl App {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = State::load();
        theme::apply(state.settings.theme, Some(&mut *window), cx);

        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search games…"));
        let exe_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("e.g. opera.exe or Binaries/Win64/Game.exe")
        });
        let subscriptions = vec![
            cx.subscribe_in(&search, window, |this, _, event: &InputEvent, _, cx| {
                if let InputEvent::Change = event {
                    this.update_results(cx);
                }
            }),
            cx.subscribe_in(
                &exe_input,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.submit_custom_exe(window, cx);
                    }
                },
            ),
            cx.observe_window_appearance(window, |this, window, cx| {
                if this.state.settings.theme == crate::storage::ThemeChoice::System {
                    theme::apply(this.state.settings.theme, Some(window), cx);
                }
            }),
        ];

        let mut app = Self {
            page: Page::Home,
            list: ListStatus::Loading,
            state,
            dispatcher: Dispatcher::default(),
            search,
            results: Vec::new(),
            exe_input,
            adding_exe_for: None,
            error: None,
            logo: icons::logo(),
            icons: HashMap::new(),
            icons_requested: HashSet::new(),
            log_generation: 0,
            _subscriptions: subscriptions,
        };
        app.load_list(cx);
        app.tick(cx);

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
        let source = self.state.settings.list_source;
        let task = cx.background_spawn(async move { GameList::load(source) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.list = match result {
                    Ok(list) => ListStatus::Ready(list),
                    Err(err) => {
                        log::error!("no game list available: {err:#}");
                        ListStatus::Failed(format!("{err:#}"))
                    }
                };
                this.update_results(cx);
                this.request_icons(cx);
            })
        })
        .detach();
    }

    /// Once a second: notice dummies closed from outside the app, and redraw
    /// the Logs tab when there are new entries.
    fn tick(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let alive = this.update(cx, |this, cx| {
                    let mut changed = !this.dispatcher.reap_exited().is_empty();
                    let generation = applog::generation();
                    if this.page == Page::Logs && generation != this.log_generation {
                        this.log_generation = generation;
                        changed = true;
                    }
                    if changed {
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

    /// Fetch icons for the user's games that are not loaded yet.
    fn request_icons(&mut self, cx: &mut Context<Self>) {
        let ListStatus::Ready(list) = &self.list else {
            return;
        };
        let wanted: Vec<(String, String)> = self
            .state
            .games
            .iter()
            .filter(|id| !self.icons_requested.contains(*id))
            .filter_map(|id| list.find(id))
            .filter_map(|g| Some((g.id.clone(), g.icon_hash.clone()?)))
            .collect();
        for (id, hash) in wanted {
            self.icons_requested.insert(id.clone());
            let task = cx.background_spawn({
                let id = id.clone();
                async move { icons::load(&id, &hash) }
            });
            cx.spawn(async move |this, cx| match task.await {
                Ok(image) => this
                    .update(cx, |this, cx| {
                        this.icons.insert(id, image);
                        cx.notify();
                    })
                    .ok(),
                Err(err) => {
                    log::warn!("no icon for {id}: {err:#}");
                    None
                }
            })
            .detach();
        }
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
            if let Some(game) = self.game(&id) {
                log::info!("added {}", game.name);
            }
            self.state.games.push(id);
            self.state.save();
            self.request_icons(cx);
            cx.notify();
        }
    }

    fn remove_game(&mut self, id: &str, cx: &mut Context<Self>) {
        let name = self.game(id).map(|g| g.name.clone());
        let mut exes: Vec<String> = self
            .game(id)
            .map(|g| g.executables.iter().map(|e| e.name.clone()).collect())
            .unwrap_or_default();
        exes.extend(self.state.custom_executables.remove(id).unwrap_or_default());
        for exe in exes {
            let _ = self.dispatcher.stop(&Key {
                app_id: id.to_string(),
                exe,
            });
        }
        self.state.games.retain(|g| g != id);
        if self.adding_exe_for.as_deref() == Some(id) {
            self.adding_exe_for = None;
        }
        self.state.save();
        log::info!("removed {}", name.as_deref().unwrap_or(id));
        cx.notify();
    }

    fn start_adding_exe(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.adding_exe_for = Some(id);
        self.exe_input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    fn submit_custom_exe(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.adding_exe_for.clone() else {
            return;
        };
        let name = self.exe_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        if crate::dummy::ExePath::parse(&name).is_none() {
            self.error = Some(format!("\"{name}\" is not a valid file name").into());
            cx.notify();
            return;
        }
        let known = self
            .game(&id)
            .is_some_and(|g| g.executables.iter().any(|e| e.name == name));
        let custom = self.state.custom_executables.entry(id.clone()).or_default();
        if !known && !custom.contains(&name) {
            custom.push(name.clone());
            self.state.save();
            log::info!("added custom executable {name} for {id}");
        }
        self.error = None;
        self.adding_exe_for = None;
        self.exe_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn remove_custom_exe(&mut self, id: &str, name: &str, cx: &mut Context<Self>) {
        let _ = self.dispatcher.stop(&Key {
            app_id: id.to_string(),
            exe: name.to_string(),
        });
        if let Some(list) = self.state.custom_executables.get_mut(id) {
            list.retain(|n| n != name);
            if list.is_empty() {
                self.state.custom_executables.remove(id);
            }
        }
        self.state.save();
        log::info!("removed custom executable {name} for {id}");
        cx.notify();
    }

    fn toggle(&mut self, key: Key, title: String, cx: &mut Context<Self>) {
        let result = if self.dispatcher.is_running(&key) {
            self.dispatcher.stop(&key)
        } else {
            self.dispatcher.launch(key, &title)
        };
        self.error = result.err().map(|err| {
            log::error!("{title}: {err:#}");
            format!("{err:#}").into()
        });
        cx.notify();
    }

    fn game(&self, id: &str) -> Option<&Game> {
        match &self.list {
            ListStatus::Ready(list) => list.find(id),
            _ => None,
        }
    }

    fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.log_generation = applog::generation();
        cx.notify();
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tabs = Page::ALL.map(|page| {
            let active = page == self.page;
            div()
                .id(page.label())
                .px_2()
                .py_1()
                .cursor_pointer()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if active {
                    theme.link
                } else {
                    theme.muted_foreground
                })
                .when(!active, |d| d.hover(|s| s.text_color(theme.link_hover)))
                .child(page.label())
                .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        });

        h_flex()
            .gap_3()
            .px_4()
            .py_3()
            .bg(theme.title_bar)
            .border_b_1()
            .border_color(theme.title_bar_border)
            .shadow_md()
            .child(img(self.logo.clone()).size_8())
            .child(
                div()
                    .flex_1()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("Discord Quest Completer"),
            )
            .child(h_flex().gap_4().children(tabs))
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let status: SharedString = match &self.list {
            ListStatus::Loading => "Loading game list…".into(),
            ListStatus::Failed(_) => "No game list".into(),
            ListStatus::Ready(list) => {
                let source = match list.source {
                    crate::gamelist::Source::Cache => {
                        format!("cached, {}", age(list.updated))
                    }
                    other => other.label().to_string(),
                };
                format!("{} games ({source})", list.games.len()).into()
            }
        };
        let loading = matches!(self.list, ListStatus::Loading);

        h_flex()
            .gap_3()
            .px_4()
            .py_1()
            .bg(theme.status_bar)
            .border_t_1()
            .border_color(theme.status_bar_border)
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(format!("{} running", self.dispatcher.running_count()))
            .child(status)
            .child(
                Button::new("reload")
                    .ghost()
                    .compact()
                    .label("Reload")
                    .loading(loading)
                    .disabled(loading)
                    .on_click(cx.listener(|this, _, _, cx| this.load_list(cx))),
            )
            .child(div().flex_1())
            .when_some(self.error.clone(), |d, err| {
                d.child(
                    div()
                        .min_w_0()
                        .max_w(relative(0.5))
                        .text_color(theme.danger)
                        .truncate()
                        .child(err),
                )
            })
    }
}

impl Render for App {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page = match self.page {
            Page::Home => self.render_home(cx).into_any_element(),
            Page::Logs => self.render_logs(cx).into_any_element(),
            Page::Settings => self.render_settings(cx).into_any_element(),
        };
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(self.render_header(cx))
            .child(div().flex_1().min_h_0().child(page))
            .child(self.render_footer(cx))
    }
}

fn section_title(text: &str, theme: &Theme) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.muted_foreground)
        .child(text.to_uppercase())
}

/// A white (dark: gray-800) panel with border and shadow, like the original's cards.
fn card(theme: &Theme) -> Div {
    v_flex()
        .w_full()
        .min_w_0()
        .gap_2()
        .p_4()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.group_box)
        .shadow_md()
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

/// Where the dummies live, for display.
fn games_dir_label() -> String {
    paths::games_dir().display().to_string()
}
