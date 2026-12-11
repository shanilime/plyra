// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::component::{
    ActiveTheme, Icon, IconName, Sizable, Theme, ThemeMode,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;

use crate::{
    game::{Game, NodeId},
    palette::{FOOTER_HEIGHT, Palette, RAIL_WIDTH, TAB_HEIGHT, WORKSPACE_PADDING},
    workspace::{ToolPanel, Workspace},
};
use shakmaty::Square;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Analysis,
    Settings,
}

impl Page {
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

struct AnalysisTab {
    id: usize,
    workspace: Workspace,
}

struct AnalysisTabs {
    tabs: Vec<AnalysisTab>,
    active: usize,
    next_id: usize,
    pending_close: Option<usize>,
}

impl AnalysisTabs {
    fn new() -> Self {
        Self {
            tabs: vec![AnalysisTab {
                id: 1,
                workspace: Workspace::new(),
            }],
            active: 0,
            next_id: 2,
            pending_close: None,
        }
    }

    fn current(&self) -> &Workspace {
        &self.tabs[self.active].workspace
    }

    fn current_mut(&mut self) -> &mut Workspace {
        &mut self.tabs[self.active].workspace
    }

    fn open(&mut self) {
        self.open_workspace(Workspace::new());
    }

    fn open_workspace(&mut self, workspace: Workspace) {
        self.tabs.push(AnalysisTab {
            id: self.next_id,
            workspace,
        });
        self.next_id += 1;
        self.active = self.tabs.len() - 1;
        self.pending_close = None;
    }

    fn select(&mut self, id: usize) {
        if let Some(index) = self.tabs.iter().position(|tab| tab.id == id) {
            self.active = index;
            self.pending_close = None;
        }
    }

    fn close(&mut self, id: usize) {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return;
        };
        if self.tabs[index].workspace.has_moves() && self.pending_close != Some(id) {
            self.pending_close = Some(id);
            return;
        }
        self.pending_close = None;
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.open();
        } else if index < self.active || self.active == self.tabs.len() {
            self.active -= 1;
        }
    }
}

pub struct Shell {
    page: Page,
    analysis: AnalysisTabs,
    focus: FocusHandle,
    message: &'static str,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            page: Page::Analysis,
            analysis: AnalysisTabs::new(),
            focus,
            message: "Local workspace",
        }
    }

    pub(crate) fn select_tool(&mut self, panel: ToolPanel, cx: &mut Context<Self>) {
        self.analysis.current_mut().select_tool(panel);
        cx.notify();
    }

    pub(crate) fn resize_board_split(&mut self, fraction: f32, cx: &mut Context<Self>) {
        self.analysis.current_mut().resize_board_split(fraction);
        cx.notify();
    }

    pub(crate) fn resize_tools_split(&mut self, fraction: f32, cx: &mut Context<Self>) {
        self.analysis.current_mut().resize_tools_split(fraction);
        cx.notify();
    }

    pub(crate) fn annotate_move(&mut self, nag: Option<u8>, cx: &mut Context<Self>) {
        self.analysis.current_mut().annotate_move(nag);
        cx.notify();
    }

    pub(crate) fn flip_board(&mut self, cx: &mut Context<Self>) {
        self.analysis.current_mut().flip();
        cx.notify();
    }

    pub(crate) fn click_square(&mut self, square: Square, cx: &mut Context<Self>) {
        self.analysis.current_mut().click_square(square);
        cx.notify();
    }

    pub(crate) fn go_to_move(&mut self, id: NodeId, cx: &mut Context<Self>) {
        self.analysis.current_mut().go_to(id);
        cx.notify();
    }

    pub(crate) fn new_analysis(&mut self, cx: &mut Context<Self>) {
        self.analysis.open();
        self.page = Page::Analysis;
        cx.notify();
    }

    pub(crate) fn copy_fen(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.analysis.current().fen()));
        self.message = "FEN copied to clipboard";
        cx.notify();
    }

    pub(crate) fn paste_fen(&mut self, cx: &mut Context<Self>) {
        self.message = match cx.read_from_clipboard().and_then(|item| item.text()) {
            Some(text) => match Workspace::from_fen(&text) {
                Ok(workspace) => {
                    self.analysis.open_workspace(workspace);
                    "Position opened in a new tab"
                }
                Err(error) => error,
            },
            None => "Clipboard does not contain text",
        };
        cx.notify();
    }

    pub(crate) fn copy_pgn(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.analysis.current().pgn()));
        self.message = "PGN copied to clipboard";
        cx.notify();
    }

    pub(crate) fn paste_pgn(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            self.message = "Clipboard does not contain text";
            cx.notify();
            return;
        };
        self.message = "Importing PGN";
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { Game::from_pgn(&text) })
                .await;
            let _ = this.update(cx, |shell, cx| {
                shell.message = match result {
                    Ok(game) => {
                        shell.analysis.open_workspace(Workspace::with_game(game));
                        shell.page = Page::Analysis;
                        "PGN opened in a new tab"
                    }
                    Err(error) => error,
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn handle_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.page != Page::Analysis {
            return;
        }
        let stroke = &event.keystroke;
        if stroke.modifiers.control || stroke.modifiers.alt || stroke.modifiers.platform {
            return;
        }
        if self.analysis.current_mut().history_key(&stroke.key) {
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn tab_bar(&self, cx: &Context<Self>) -> Div {
        let colors = Palette::new(cx.theme().is_dark());
        let bar = div()
            .flex()
            .items_center()
            .h(px(TAB_HEIGHT))
            .flex_shrink_0()
            .bg(colors.panel)
            .border_b_1()
            .border_color(colors.border);
        if self.page != Page::Analysis {
            return bar.child(
                div()
                    .px_4()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.page.title()),
            );
        }

        let mut tabs = div()
            .id("analysis-tabs")
            .h_full()
            .flex_1()
            .min_w_0()
            .flex()
            .overflow_x_scroll();
        for (index, tab) in self.analysis.tabs.iter().enumerate() {
            let id = tab.id;
            let active = index == self.analysis.active;
            let confirming = self.analysis.pending_close == Some(id);
            let name = if id == 1 {
                "Analysis Board".to_owned()
            } else {
                format!("Analysis {id}")
            };
            let mut item = div()
                .h_full()
                .flex()
                .flex_shrink_0()
                .items_center()
                .border_r_1()
                .border_color(colors.border);
            if active {
                item = item
                    .bg(colors.background)
                    .border_t_2()
                    .border_color(colors.accent);
            }
            item = item
                .child(
                    div()
                        .id(ElementId::named_usize("analysis-select", id))
                        .h_full()
                        .flex()
                        .items_center()
                        .px_3()
                        .text_sm()
                        .text_color(if active { colors.text } else { colors.muted })
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.raised))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.analysis.select(id);
                            cx.notify();
                        }))
                        .gap_2()
                        .child(Icon::new(IconName::LayoutDashboard))
                        .child(name),
                )
                .child(
                    div()
                        .id(ElementId::named_usize("analysis-close", id))
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .text_sm()
                        .text_color(if confirming {
                            colors.accent
                        } else {
                            colors.muted
                        })
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.raised))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.analysis.close(id);
                            cx.notify();
                        }))
                        .child(if confirming { "Close?" } else { "×" }),
                );
            tabs = tabs.child(item);
        }

        bar.child(tabs).child(
            div()
                .id("new-analysis-tab")
                .h_full()
                .w(px(TAB_HEIGHT))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .border_l_1()
                .border_color(colors.border)
                .text_lg()
                .cursor_pointer()
                .hover(|style| style.bg(colors.raised))
                .on_click(cx.listener(|shell, _, _, cx| {
                    shell.new_analysis(cx);
                }))
                .child(Icon::new(IconName::Plus)),
        )
    }

    fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            cx.notify();
        }
    }

    fn sidebar(&self, cx: &Context<Self>) -> Div {
        let colors = Palette::new(cx.theme().is_dark());
        let link = |page: Page, icon: IconName| {
            let active = self.page == page;
            div()
                .id(page.id())
                .size(px(RAIL_WIDTH))
                .flex()
                .items_center()
                .justify_center()
                .border_l_2()
                .border_r_2()
                .border_color(if active { colors.accent } else { colors.panel })
                .text_color(if active { colors.text } else { colors.muted })
                .cursor_pointer()
                .hover(|style| style.bg(colors.raised))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate(page, cx);
                }))
                .child(Icon::new(icon).with_size(px(24.)))
        };
        div()
            .flex()
            .flex_col()
            .w(px(RAIL_WIDTH))
            .flex_shrink_0()
            .bg(colors.panel)
            .border_r_1()
            .border_color(colors.border)
            .child(link(Page::Analysis, IconName::LayoutDashboard))
            .child(link(Page::Home, IconName::FolderOpen))
            .child(div().flex_1())
            .child(link(Page::Settings, IconName::Settings))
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
            Page::Analysis => self.analysis.current().render(window, cx),
            Page::Settings => Self::settings(cx),
        };

        div()
            .size_full()
            .flex()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|shell, event, _, cx| {
                shell.handle_key(event, cx);
            }))
            .bg(colors.background)
            .text_color(colors.text)
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.tab_bar(cx))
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
                            .child(self.message),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::AnalysisTabs;
    use shakmaty::Square;

    #[test]
    fn tabs_keep_independent_games_and_confirm_close() {
        let mut tabs = AnalysisTabs::new();
        tabs.current_mut().click_square(Square::E2);
        tabs.current_mut().click_square(Square::E4);
        assert!(tabs.current().has_moves());

        tabs.open();
        assert!(!tabs.current().has_moves());
        tabs.select(1);
        assert!(tabs.current().has_moves());
        tabs.close(1);
        assert_eq!(tabs.pending_close, Some(1));
        assert_eq!(tabs.tabs.len(), 2);
        tabs.close(1);
        assert_eq!(tabs.tabs.len(), 1);
        assert!(!tabs.current().has_moves());
        tabs.close(2);
        assert_eq!(tabs.tabs.len(), 1);
        assert_eq!(tabs.tabs[0].id, 3);
    }
}
