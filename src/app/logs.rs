//! Logs tab: what the app did, newest last.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use log::Level;

use super::{App, card, section_title};
use crate::applog;

impl App {
    pub(super) fn render_logs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let entries = applog::entries();
        let rows: Vec<AnyElement> = entries
            .iter()
            .map(|entry| {
                let color = match entry.level {
                    Level::Error => theme.red,
                    Level::Warn => theme.yellow,
                    Level::Info => theme.blue,
                    Level::Debug | Level::Trace => theme.green,
                };
                h_flex()
                    .gap_2()
                    .items_start()
                    .text_sm()
                    .font_family(theme.mono_font_family.clone())
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child(format!("[{}]", entry.time)),
                    )
                    .child(
                        div()
                            .w_16()
                            .flex_none()
                            .text_color(color)
                            .child(format!("[{}]", entry.level)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_normal()
                            .child(entry.message.clone()),
                    )
                    .into_any_element()
            })
            .collect();

        v_flex()
            .size_full()
            .gap_3()
            .p_4()
            .child(
                h_flex()
                    .child(div().flex_1().child(section_title("Logs", &theme)))
                    .child(
                        Button::new("clear-logs")
                            .ghost()
                            .compact()
                            .label("Clear logs")
                            .on_click(cx.listener(|_, _, _, cx| {
                                applog::clear();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                card(&theme)
                    .id("log-entries")
                    .flex_1()
                    .gap_1()
                    .overflow_y_scroll()
                    .when(rows.is_empty(), |d| {
                        d.child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child("No logs yet."),
                        )
                    })
                    .children(rows),
            )
    }
}
