#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod applog;
mod changelog;
mod dispatcher;
mod dummy;
mod gamelist;
mod icons;
mod paths;
mod storage;
mod theme;
mod update;

use gpui_kit::*;

fn main() {
    applog::init();

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            theme::init(cx);

            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Discord Quest Completer".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1000.), px(700.)),
                    cx,
                ))),
                app_id: Some("discord-quest-completer".into()),
                window_min_size: Some(size(px(820.), px(560.))),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| app::App::new(window, cx))
            })
            .detach_and_log_err(cx);

            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
        });
}
