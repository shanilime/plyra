// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::component::{
    ActiveTheme,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;

use crate::shell::Shell;

// A static starting-position preview, not a chess rules implementation.
const START: [[&str; 8]; 8] = [
    ["bR", "bN", "bB", "bQ", "bK", "bB", "bN", "bR"],
    ["bP"; 8],
    [""; 8],
    [""; 8],
    [""; 8],
    [""; 8],
    ["wP"; 8],
    ["wR", "wN", "wB", "wQ", "wK", "wB", "wN", "wR"],
];

pub(crate) struct Workspace {
    flipped: bool,
}

impl Workspace {
    pub(crate) fn new() -> Self {
        Self { flipped: false }
    }

    pub(crate) fn flip(&mut self) {
        self.flipped = !self.flipped;
    }

    fn board(&self, side: Pixels) -> Div {
        let square = side / 8.0;
        let mut board = div().size(side).flex().flex_col().flex_shrink_0();

        for row in 0..8 {
            let rank = if self.flipped { 7 - row } else { row };
            let mut line = div().flex().h(square).flex_shrink_0();

            for col in 0..8 {
                let file = if self.flipped { 7 - col } else { col };
                let color = if (rank + file) % 2 == 0 {
                    rgb(0xe0e4dd)
                } else {
                    rgb(0x779487)
                };
                let cell = div()
                    .size(square)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(color);
                let piece = START[rank][file];
                if piece.is_empty() {
                    line = line.child(cell);
                } else {
                    let path = SharedString::from(format!("pieces/staunty/{piece}.svg"));
                    line = line.child(cell.child(img(path).size(square * 0.92)));
                }
            }

            board = board.child(line);
        }

        board
    }

    fn panel(title: &'static str, message: &'static str, cx: &Context<Shell>) -> Div {
        let theme = cx.theme();
        let header = div()
            .h(px(36.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .px_3()
            .bg(theme.muted)
            .border_b_1()
            .border_color(theme.border)
            .font_weight(FontWeight::MEDIUM)
            .text_sm()
            .child(title);
        let empty = div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .p_3()
            .text_sm()
            .text_color(theme.muted_foreground)
            .child(message);

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .border_1()
            .border_color(theme.border)
            .rounded_md()
            .overflow_hidden()
            .child(header)
            .child(empty)
    }

    pub(crate) fn render(&self, window: &Window, cx: &Context<Shell>) -> Div {
        let theme = cx.theme();
        let viewport = window.viewport_size();
        // Sidebar, analysis panels, workspace padding and column gap.
        let available_width = viewport.width - px(144. + 292. + 24. + 12.);
        // Shell header/footer, workspace padding, toolbar, two gaps and status.
        let available_height = viewport.height - px(48. + 28. + 24. + 36. + 16. + 20.);
        // Leave four pixels of breathing room on every side of the board.
        let available_width = available_width - px(8.);
        let available_height = available_height - px(8.);
        let side = if available_width < available_height {
            available_width
        } else {
            available_height
        };
        let side = side.max(px(0.));

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(36.))
            .flex_shrink_0()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child("Starting position"),
            )
            .child(
                Button::new("flip-board")
                    .ghost()
                    .label("Flip board")
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.flip_board(cx);
                    })),
            );

        let board_area = div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .child(self.board(side));

        let board_column = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(toolbar)
            .child(board_area)
            .child(
                div()
                    .h(px(20.))
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Board preview · move input is not implemented"),
            );

        let panels = div()
            .w(px(292.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(Self::panel("Game notation", "No moves yet", cx))
            .child(Self::panel("Engine analysis", "No engine connected", cx));

        div()
            .size_full()
            .flex()
            .gap_3()
            .child(board_column)
            .child(panels)
    }
}
