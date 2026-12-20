//! Games tab: every game in Discord's list, filterable by text and first letter.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::select::Select;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{App, ListStatus, section_title};
use crate::gamelist::Letter;

const ROW_HEIGHT: f32 = 44.;
/// Fixed widths so the executable info and the buttons line up in columns.
const DETAIL_WIDTH: f32 = 110.;
const BUTTON_WIDTH: f32 = 80.;

impl App {
    /// Recompute the Games tab's rows after the list, filter or letter changed.
    pub(super) fn update_browse(&mut self, cx: &mut Context<Self>) {
        let filter = self.games_filter.read(cx).value();
        self.browse = match &self.list {
            ListStatus::Ready(list) => list.browse(&filter, self.letter, self.exe_filter),
            _ => Vec::new(),
        };
        self.browse_scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn set_letter(&mut self, letter: Letter, cx: &mut Context<Self>) {
        self.letter = letter;
        self.update_browse(cx);
    }

    pub(super) fn render_games(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let letters: Vec<AnyElement> = Letter::all()
            .into_iter()
            .map(|letter| {
                let label = letter.label();
                let button = Button::new(SharedString::from(format!("letter-{label}")))
                    .xsmall()
                    .compact()
                    .label(label)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_letter(letter, cx)));
                if letter == self.letter {
                    button.primary().into_any_element()
                } else {
                    button.ghost().into_any_element()
                }
            })
            .collect();

        let total = match &self.list {
            ListStatus::Ready(list) => list.games.len(),
            _ => 0,
        };
        let count = if self.browse.len() == total {
            format!("{total} games")
        } else {
            format!("{} of {total} games", self.browse.len())
        };
        let hint = match &self.list {
            ListStatus::Loading => Some("Loading Discord's game list…".to_string()),
            ListStatus::Failed(err) => Some(format!("Could not load the game list: {err}")),
            ListStatus::Ready(_) if self.browse.is_empty() => Some("No games found.".to_string()),
            ListStatus::Ready(_) => None,
        };

        let list = uniform_list(
            "all-games",
            self.browse.len(),
            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                this.render_game_rows(range, cx)
            }),
        )
        .track_scroll(&self.browse_scroll)
        .size_full();

        v_flex()
            .size_full()
            .gap_3()
            .p_4()
            .child(
                h_flex()
                    .gap_3()
                    .child(section_title("All games", &theme))
                    .child(
                        Select::new(&self.exe_select)
                            .small()
                            .w(px(190.))
                            .menu_width(px(190.)),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(count),
                    ),
            )
            .child(Input::new(&self.games_filter).cleanable(true))
            .child(h_flex().flex_wrap().gap_1().children(letters))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.group_box)
                    .shadow_md()
                    .map(|d| match hint {
                        Some(hint) => d.child(
                            div()
                                .p_2()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(hint),
                        ),
                        None => d.child(list),
                    }),
            )
    }

    /// The visible rows of the virtualized list.
    fn render_game_rows(
        &mut self,
        range: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let ListStatus::Ready(list) = &self.list else {
            return Vec::new();
        };
        range
            .filter_map(|row| self.browse.get(row).map(|&i| &list.games[i]))
            .map(|game| {
                let added = self.state.games.contains(&game.id);
                let (exes, _) = game.launchable_executables();
                let id = game.id.clone();
                let detail = match exes.len() {
                    0 => "no executable".to_string(),
                    1 => "1 executable".to_string(),
                    n => format!("{n} executables"),
                };
                h_flex()
                    .id(SharedString::from(format!("game-{}", game.id)))
                    // Rows of a uniform list are sized to their content unless told otherwise.
                    .w_full()
                    .h(px(ROW_HEIGHT))
                    .gap_3()
                    .px_3()
                    .rounded_md()
                    .hover(|s| s.bg(theme.list_hover))
                    .child(
                        div().flex_none().w(px(BUTTON_WIDTH)).child(
                            Button::new(SharedString::from(format!("browse-add-{}", game.id)))
                                .compact()
                                .w_full()
                                .when(!added, |b| b.primary())
                                .label(if added { "Added" } else { "Add" })
                                .disabled(added)
                                .on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.add_game(id.clone(), cx)
                                    }),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w(px(DETAIL_WIDTH))
                            .text_xs()
                            .text_color(if exes.is_empty() {
                                theme.warning
                            } else {
                                theme.muted_foreground
                            })
                            .child(detail),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(game.name.clone()))
                    .into_any_element()
            })
            .collect()
    }
}
