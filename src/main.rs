// SPDX-License-Identifier: GPL-3.0-or-later

mod shell;
mod workspace;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;
use shell::Shell;

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(780.), px(520.))),
                ..Default::default()
            },
            cx,
            |window, cx| {
                window.set_window_title("Plyra");
                cx.new(|_| Shell::new())
            },
        )
        .detach_and_log_err(cx);
    });
}
