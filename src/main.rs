// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::component::{
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;

struct Plyra;

impl Render for Plyra {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .child(div().text_3xl().child("Plyra"))
            .child(Label::new("Everything chess. No compromises."))
            .child(Label::new("Native desktop prototype"))
            .child(
                Button::new("test-input")
                    .primary()
                    .label("Test input")
                    .on_click(|_, _, _| println!("Plyra: input received")),
            )
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        open_window(WindowOptions::default(), cx, |window, cx| {
            window.set_window_title("Plyra");
            cx.new(|_| Plyra)
        })
        .detach_and_log_err(cx);
    });
}
