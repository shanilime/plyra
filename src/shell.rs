// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::component::{
    ActiveTheme, Theme, ThemeMode,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;

use crate::{game::NodeId, workspace::Workspace};
use shakmaty::{Role, Square};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Analysis,
    Settings,
}

impl Page {
    const ALL: [Self; 3] = [Self::Home, Self::Analysis, Self::Settings];

    fn title(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Analysis => "Analysis",
            Self::Settings => "Settings",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Home => "nav-home",
            Self::Analysis => "nav-analysis",
            Self::Settings => "nav-settings",
        }
    }
}

pub struct Shell {
    page: Page,
    workspace: Workspace,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            page: Page::Analysis,
            workspace: Workspace::new(),
        }
    }

    pub(crate) fn flip_board(&mut self, cx: &mut Context<Self>) {
        self.workspace.flip();
        cx.notify();
    }

    pub(crate) fn click_square(&mut self, square: Square, cx: &mut Context<Self>) {
        self.workspace.click_square(square);
        cx.notify();
    }

    pub(crate) fn promote(&mut self, role: Role, cx: &mut Context<Self>) {
        self.workspace.promote(role);
        cx.notify();
    }

    pub(crate) fn cancel_promotion(&mut self, cx: &mut Context<Self>) {
        self.workspace.cancel_promotion();
        cx.notify();
    }

    pub(crate) fn go_to_move(&mut self, id: NodeId, cx: &mut Context<Self>) {
        self.workspace.go_to(id);
        cx.notify();
    }

    pub(crate) fn reset_game(&mut self, cx: &mut Context<Self>) {
        self.workspace.reset();
        cx.notify();
    }

    fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            cx.notify();
        }
    }

    fn sidebar(&self, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .w(px(144.))
            .flex_shrink_0()
            .p_3()
            .gap_2()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .pb_4()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Plyra"),
            )
            .child(
                div()
                    .px_2()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child("WORKSPACE"),
            )
            .children(Page::ALL.map(|page| {
                let button = Button::new(page.id())
                    .w_full()
                    .label(page.title())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.navigate(page, cx);
                    }));

                if self.page == page {
                    button.secondary()
                } else {
                    button.ghost()
                }
            }))
            .child(div().flex_1())
            .child(
                div()
                    .px_2()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(concat!("Plyra ", env!("CARGO_PKG_VERSION"))),
            )
    }

    fn home(cx: &Context<Self>) -> Div {
        let muted = cx.theme().muted_foreground;
        let border = cx.theme().border;
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_3xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Welcome to Plyra"),
                    )
                    .child(
                        div()
                            .text_color(muted)
                            .child("A native, open-source chess workspace."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p_5()
                    .rounded_lg()
                    .border_1()
                    .border_color(border)
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Analysis workspace"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child("The foundation for board editing and engine analysis."),
                    )
                    .child(
                        div().child(
                            Button::new("open-analysis")
                                .primary()
                                .label("Open workspace")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.navigate(Page::Analysis, cx);
                                })),
                        ),
                    ),
            )
    }

    fn settings(cx: &Context<Self>) -> Div {
        let dark = cx.theme().is_dark();
        let muted = cx.theme().muted_foreground;
        let border = cx.theme().border;
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Appearance"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p_5()
                    .border_1()
                    .rounded_lg()
                    .border_color(border)
                    .child(div().font_weight(FontWeight::MEDIUM).child("Theme"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child("Choose a theme for the current session."),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                if dark {
                                    Button::new("theme-light").ghost()
                                } else {
                                    Button::new("theme-light").secondary()
                                }
                                .label("Light")
                                .on_click(|_, window, cx| {
                                    Theme::change(ThemeMode::Light, Some(window), cx);
                                }),
                            )
                            .child(
                                if dark {
                                    Button::new("theme-dark").secondary()
                                } else {
                                    Button::new("theme-dark").ghost()
                                }
                                .label("Dark")
                                .on_click(|_, window, cx| {
                                    Theme::change(ThemeMode::Dark, Some(window), cx);
                                }),
                            ),
                    ),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let background = cx.theme().background;
        let foreground = cx.theme().foreground;
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;

        let content = match self.page {
            Page::Home => Self::home(cx),
            Page::Analysis => self.workspace.render(window, cx),
            Page::Settings => Self::settings(cx),
        };

        div()
            .size_full()
            .flex()
            .bg(background)
            .text_color(foreground)
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(48.))
                            .flex_shrink_0()
                            .px_5()
                            .border_b_1()
                            .border_color(border)
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.page.title()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .p_3()
                            .child(content),
                    )
                    .child(
                        div()
                            .h(px(28.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .px_4()
                            .border_t_1()
                            .border_color(border)
                            .text_xs()
                            .text_color(muted)
                            .child("Development build"),
                    ),
            )
    }
}
