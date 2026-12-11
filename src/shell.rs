// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::component::{
    ActiveTheme, Theme, ThemeMode,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;

use crate::{
    game::NodeId,
    palette::{FOOTER_HEIGHT, Palette, RAIL_WIDTH, TAB_HEIGHT, WORKSPACE_PADDING},
    workspace::Workspace,
};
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
        let colors = Palette::new(cx.theme().is_dark());
        div()
            .flex()
            .flex_col()
            .w(px(RAIL_WIDTH))
            .flex_shrink_0()
            .gap_1()
            .bg(colors.panel)
            .border_r_1()
            .border_color(colors.border)
            .child(
                div()
                    .h(px(TAB_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_weight(FontWeight::BOLD)
                    .text_lg()
                    .text_color(colors.accent)
                    .child("Plyra"),
            )
            .children(Page::ALL.map(|page| {
                let active = self.page == page;
                let label = div()
                    .id(page.id())
                    .h(px(48.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .hover(|style| style.bg(colors.raised))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.navigate(page, cx);
                    }));
                if active {
                    label
                        .bg(colors.selection)
                        .text_color(colors.accent)
                        .border_l_2()
                        .border_color(colors.accent)
                        .child(page.title())
                } else {
                    label.text_color(colors.muted).child(page.title())
                }
            }))
            .child(div().flex_1())
            .child(
                div()
                    .p_2()
                    .text_xs()
                    .text_color(colors.muted)
                    .child(env!("CARGO_PKG_VERSION")),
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
        let colors = Palette::new(cx.theme().is_dark());

        let content = match self.page {
            Page::Home => Self::home(cx),
            Page::Analysis => self.workspace.render(window, cx),
            Page::Settings => Self::settings(cx),
        };

        div()
            .size_full()
            .flex()
            .bg(colors.background)
            .text_color(colors.text)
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
                            .h(px(TAB_HEIGHT))
                            .flex_shrink_0()
                            .bg(colors.panel)
                            .border_b_1()
                            .border_color(colors.border)
                            .child(
                                div()
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .px_4()
                                    .bg(colors.background)
                                    .border_r_1()
                                    .border_t_2()
                                    .border_color(colors.accent)
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(match self.page {
                                        Page::Analysis => "Analysis Board",
                                        page => page.title(),
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .p(px(WORKSPACE_PADDING))
                            .child(content),
                    )
                    .child(
                        div()
                            .h(px(FOOTER_HEIGHT))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .px_3()
                            .bg(colors.panel)
                            .border_t_1()
                            .border_color(colors.border)
                            .text_xs()
                            .text_color(colors.muted)
                            .child("Local workspace"),
                    ),
            )
    }
}
