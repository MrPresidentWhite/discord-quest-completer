#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dispatcher;
mod dummy;
mod gamelist;
mod paths;
mod storage;

use gpui_kit::*;

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("warn,discord_quest_completer=info"),
    )
    .init();

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::component::Theme::sync_system_appearance(None, cx);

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
