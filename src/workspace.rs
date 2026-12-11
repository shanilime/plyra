// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::component::{
    ActiveTheme, Icon, IconName,
    button::{Button, ButtonVariants},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use shakmaty::{Bitboard, Color, Piece, Position, Role, Square};

use crate::{
    game::{Game, NodeId},
    palette::{FOOTER_HEIGHT, PANEL_GAP, Palette, RAIL_WIDTH, TAB_HEIGHT, WORKSPACE_PADDING},
    shell::Shell,
};

fn piece_path(piece: Piece) -> &'static str {
    match (piece.color, piece.role) {
        (Color::White, Role::Pawn) => "pieces/staunty/wP.svg",
        (Color::White, Role::Knight) => "pieces/staunty/wN.svg",
        (Color::White, Role::Bishop) => "pieces/staunty/wB.svg",
        (Color::White, Role::Rook) => "pieces/staunty/wR.svg",
        (Color::White, Role::Queen) => "pieces/staunty/wQ.svg",
        (Color::White, Role::King) => "pieces/staunty/wK.svg",
        (Color::Black, Role::Pawn) => "pieces/staunty/bP.svg",
        (Color::Black, Role::Knight) => "pieces/staunty/bN.svg",
        (Color::Black, Role::Bishop) => "pieces/staunty/bB.svg",
        (Color::Black, Role::Rook) => "pieces/staunty/bR.svg",
        (Color::Black, Role::Queen) => "pieces/staunty/bQ.svg",
        (Color::Black, Role::King) => "pieces/staunty/bK.svg",
    }
}

fn display_square(row: u32, col: u32, flipped: bool) -> Square {
    let (rank, file) = if flipped {
        (row, 7 - col)
    } else {
        (7 - row, col)
    };
    Square::new(rank * 8 + file)
}

/// Promotion choices extend inward from the destination rank, in board coordinates.
fn promotion_choice(to: Square, square: Square) -> Option<Role> {
    let to = to.to_usize();
    let square = square.to_usize();
    if to % 8 != square % 8 {
        return None;
    }
    let distance = (to / 8).abs_diff(square / 8);
    [Role::Queen, Role::Knight, Role::Rook, Role::Bishop]
        .get(distance)
        .copied()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToolPanel {
    Analysis,
    Annotate,
    Info,
}

#[derive(Clone)]
struct BoardSplit;

#[derive(Clone)]
struct ToolsSplit;

struct ResizePreview;

impl Render for ResizePreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size(px(0.))
    }
}

pub(crate) struct Workspace {
    flipped: bool,
    game: Game,
    selected: Option<Square>,
    pending_promotion: Option<(Square, Square)>,
    notation_scroll: ScrollHandle,
    tool_panel: ToolPanel,
    board_split: f32,
    tools_split: f32,
}

impl Workspace {
    pub(crate) fn new() -> Self {
        Self::with_game(Game::default())
    }

    pub(crate) fn from_fen(text: &str) -> Result<Self, &'static str> {
        Game::from_fen(text).map(Self::with_game)
    }

    pub(crate) fn fen(&self) -> String {
        self.game.fen()
    }

    pub(crate) fn pgn(&self) -> String {
        self.game.to_pgn()
    }

    pub(crate) fn with_game(game: Game) -> Self {
        Self {
            flipped: false,
            game,
            selected: None,
            pending_promotion: None,
            notation_scroll: ScrollHandle::new(),
            tool_panel: ToolPanel::Analysis,
            board_split: 0.53,
            tools_split: 0.5,
        }
    }

    pub(crate) fn select_tool(&mut self, panel: ToolPanel) {
        self.tool_panel = panel;
    }

    pub(crate) fn resize_board_split(&mut self, fraction: f32) {
        self.board_split = fraction.clamp(0.35, 0.68);
    }

    pub(crate) fn resize_tools_split(&mut self, fraction: f32) {
        self.tools_split = fraction.clamp(0.25, 0.65);
    }

    pub(crate) fn annotate_move(&mut self, nag: Option<u8>) {
        self.game.set_move_annotation(nag);
    }

    pub(crate) fn click_square(&mut self, square: Square) {
        if let Some((_, to)) = self.pending_promotion {
            if let Some(role) = promotion_choice(to, square) {
                self.promote(role);
            } else {
                self.cancel_promotion();
            }
            return;
        }

        if self.selected == Some(square) {
            self.selected = None;
        } else if self.game.position().us().contains(square) {
            self.selected = Some(square);
        } else if let Some(from) = self.selected {
            if self.game.needs_promotion(from, square) {
                self.pending_promotion = Some((from, square));
            } else if self.game.play(from, square, None) {
                self.selected = None;
                self.reveal_current_move();
            }
        }
    }

    pub(crate) fn promote(&mut self, role: Role) {
        if let Some((from, to)) = self.pending_promotion
            && self.game.play(from, to, Some(role))
        {
            self.pending_promotion = None;
            self.selected = None;
            self.reveal_current_move();
        }
    }

    pub(crate) fn cancel_promotion(&mut self) {
        self.pending_promotion = None;
    }

    pub(crate) fn go_to(&mut self, id: NodeId) {
        self.game.go_to(id);
        self.selected = None;
        self.pending_promotion = None;
        self.reveal_current_move();
    }

    fn reveal_current_move(&self) {
        let offset = usize::from(self.game.root_position().turn() == Color::Black);
        let row = (self.game.current_ply().saturating_sub(1) + offset) / 2;
        self.notation_scroll.scroll_to_item(row);
    }

    pub(crate) fn has_moves(&self) -> bool {
        self.game.has_content()
    }

    pub(crate) fn history_key(&mut self, key: &str) -> bool {
        if key == "escape" && self.pending_promotion.is_some() {
            self.cancel_promotion();
            return true;
        }
        let target = match key {
            "left" => self.game.previous(),
            "right" => self.game.next(),
            "home" => Some(0),
            "end" => Some(self.game.end()),
            _ => return false,
        };
        if let Some(id) = target {
            self.go_to(id);
        }
        true
    }

    pub(crate) fn flip(&mut self) {
        self.flipped = !self.flipped;
    }

    fn board(&self, side: Pixels, checkmate: bool, cx: &Context<Shell>) -> Div {
        let square = side / 8.0;
        let mut board = div().size(side).flex().flex_col().flex_shrink_0();
        let position = self.game.position();
        let checkers = position.checkers();
        let checked_king = if checkers.is_empty() {
            Bitboard::EMPTY
        } else {
            position.our(Role::King)
        };
        let targets = self
            .selected
            .map_or(Bitboard::EMPTY, |from| self.game.legal_targets(from));

        for row in 0..8 {
            let mut line = div().flex().h(square).flex_shrink_0();

            for col in 0..8 {
                let sq = display_square(row, col, self.flipped);
                let is_target = targets.contains(sq);
                let is_last = self
                    .game
                    .last_move()
                    .is_some_and(|(from, to)| sq == from || sq == to);
                let king_in_check = checked_king.contains(sq);
                let choice = self
                    .pending_promotion
                    .and_then(|(_, to)| promotion_choice(to, sq));
                let color = if choice.is_some() {
                    rgb(0xe4e8ec)
                } else if self.pending_promotion.is_some() {
                    if sq.is_light() {
                        rgb(0x92979d)
                    } else {
                        rgb(0x69717a)
                    }
                } else if king_in_check {
                    rgb(0xc84444)
                } else if checkers.contains(sq) {
                    rgb(0xd86a61)
                } else if self.selected == Some(sq) {
                    rgb(0x82a8ca)
                } else if is_last {
                    rgb(0x719abd)
                } else if sq.is_light() {
                    rgb(0xe4e8ec)
                } else {
                    rgb(0x89949f)
                };
                let piece = if let Some(role) = choice {
                    Some(Piece {
                        color: position.turn(),
                        role,
                    })
                } else {
                    position.board().piece_at(sq)
                };
                let mut cell = div()
                    .id(ElementId::named_usize("board-square", sq.to_usize()))
                    .size(square)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(color)
                    .cursor_pointer()
                    .relative()
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.click_square(sq, cx);
                    }));

                if choice.is_some() {
                    cell = cell
                        .border_1()
                        .border_color(rgb(0x71899e))
                        .hover(|style| style.bg(rgb(0x9ec1e1)));
                }
                if let Some(piece) = piece {
                    cell =
                        cell.child(img(SharedString::from(piece_path(piece))).size(square * 0.94));
                }
                if is_target && self.pending_promotion.is_none() {
                    let marker = if piece.is_some() {
                        div()
                            .absolute()
                            .size(square)
                            .rounded_full()
                            .border_4()
                            .border_color(rgb(0x4c606e))
                    } else {
                        div()
                            .absolute()
                            .size(square * 0.24)
                            .rounded_full()
                            .bg(rgb(0x4c606e))
                    };
                    cell = cell.child(marker);
                }
                if checkmate && king_in_check && self.pending_promotion.is_none() {
                    cell = cell.child(
                        div()
                            .absolute()
                            .top(px(3.))
                            .right(px(3.))
                            .size(square * 0.30)
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(0x812d32))
                            .text_color(rgb(0xffffff))
                            .font_weight(FontWeight::BOLD)
                            .text_size(square * 0.23)
                            .child("#"),
                    );
                }
                // Labels follow the actual square, not the screen orientation.
                let label_color = if king_in_check || checkers.contains(sq) {
                    rgb(0xffffff)
                } else if sq.is_light() {
                    rgb(0x566675)
                } else {
                    rgb(0xf3f5f7)
                };
                if col == 0 && choice.is_none() {
                    cell = cell.child(
                        div()
                            .absolute()
                            .top(px(2.))
                            .left(px(3.))
                            .text_size(square * 0.16)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(label_color)
                            .child((sq.to_usize() / 8 + 1).to_string()),
                    );
                }
                if row == 7 && choice.is_none() {
                    cell = cell.child(
                        div()
                            .absolute()
                            .bottom(px(1.))
                            .right(px(3.))
                            .text_size(square * 0.16)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(label_color)
                            .child(char::from(b'a' + (sq.to_usize() % 8) as u8).to_string()),
                    );
                }
                line = line.child(cell);
            }

            board = board.child(line);
        }

        board
    }

    fn tools(&self, cx: &Context<Shell>) -> Div {
        let colors = Palette::new(cx.theme().is_dark());
        let mut tabs = div()
            .flex()
            .h(px(36.))
            .flex_shrink_0()
            .border_b_1()
            .border_color(colors.border);
        for (panel, id, label, icon) in [
            (
                ToolPanel::Analysis,
                "tool-analysis",
                "Analysis",
                IconName::Search,
            ),
            (
                ToolPanel::Annotate,
                "tool-annotate",
                "Annotate",
                IconName::File,
            ),
            (ToolPanel::Info, "tool-info", "Info", IconName::Info),
        ] {
            let active = self.tool_panel == panel;
            tabs = tabs.child(
                div()
                    .id(id)
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .text_sm()
                    .border_b_2()
                    .border_color(if active { colors.accent } else { colors.panel })
                    .text_color(if active { colors.text } else { colors.muted })
                    .cursor_pointer()
                    .hover(|style| style.bg(colors.raised))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.select_tool(panel, cx);
                    }))
                    .child(Icon::new(icon))
                    .child(label),
            );
        }
        let mut body = div()
            .id("tool-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_3()
            .flex()
            .flex_col()
            .gap_2();
        match self.tool_panel {
            ToolPanel::Analysis => {
                body = body
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child("Engines"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .text_color(colors.muted)
                            .child("No engine connected"),
                    );
            }
            ToolPanel::Info => {
                for name in ["White", "Black", "Event", "Site", "Date", "Round", "Result"] {
                    body = body.child(
                        div()
                            .flex()
                            .gap_2()
                            .text_sm()
                            .child(div().w(px(60.)).text_color(colors.muted).child(name))
                            .child(self.game.tag(name).to_owned()),
                    );
                }
            }
            ToolPanel::Annotate => {
                body = body.child(div().text_sm().child("Move annotation"));
                let mut buttons = div().flex().flex_wrap().gap_1();
                for (id, label, nag) in [
                    ("nag-good", "!", Some(1)),
                    ("nag-mistake", "?", Some(2)),
                    ("nag-brilliant", "!!", Some(3)),
                    ("nag-blunder", "??", Some(4)),
                    ("nag-interesting", "!?", Some(5)),
                    ("nag-dubious", "?!", Some(6)),
                    ("nag-clear", "Clear", None),
                ] {
                    let mut button = div()
                        .id(id)
                        .px_3()
                        .py_1()
                        .rounded_sm()
                        .bg(colors.raised)
                        .text_sm()
                        .child(label);
                    if self.game.current() != 0 {
                        button = button
                            .cursor_pointer()
                            .hover(|style| style.bg(colors.selection))
                            .on_click(cx.listener(move |shell, _, _, cx| {
                                shell.annotate_move(nag, cx);
                            }));
                    } else {
                        button = button.text_color(colors.muted);
                    }
                    buttons = buttons.child(button);
                }
                body = body.child(buttons);
                if self.game.current() == 0 {
                    body = body.child(
                        div()
                            .text_sm()
                            .text_color(colors.muted)
                            .child("Select a move first"),
                    );
                }
                let comment = self.game.comment();
                if !comment.is_empty() {
                    body = body.child(div().text_sm().child(comment));
                }
            }
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(colors.panel)
            .border_1()
            .border_color(colors.border)
            .rounded_sm()
            .overflow_hidden()
            .child(tabs)
            .child(body)
    }

    fn move_column(&self, parent: NodeId, active: NodeId, cx: &Context<Shell>) -> Div {
        let colors = Palette::new(cx.theme().is_dark());
        let mut column = div().flex_1().min_w_0().flex().flex_col().gap_1();
        // Keep the active continuation at the top; other children remain selectable.
        for id in std::iter::once(active).chain(
            self.game
                .children(parent)
                .iter()
                .copied()
                .filter(|&id| id != active),
        ) {
            let mut san = self.game.san(id).expect("non-root move").to_string();
            san.push_str(&self.game.move_glyphs(id));
            let mut chip = div()
                .id(ElementId::named_usize("notation-move", id))
                .px_2()
                .py_1()
                .rounded_sm()
                .text_sm()
                .cursor_pointer()
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.go_to_move(id, cx);
                }));
            if id == self.game.current() {
                chip = chip
                    .bg(colors.selection)
                    .text_color(colors.accent)
                    .font_weight(FontWeight::SEMIBOLD);
            } else if id == active {
                chip = chip
                    .font_weight(FontWeight::MEDIUM)
                    .hover(|style| style.bg(colors.border));
            } else {
                chip = chip
                    .text_color(colors.muted)
                    .hover(|style| style.bg(colors.border));
            }
            let label = if id == active {
                san
            } else {
                format!("↳ {san}")
            };
            column = column.child(chip.child(label));
        }
        column
    }

    fn notation(&self, cx: &Context<Shell>) -> Div {
        let colors = Palette::new(cx.theme().is_dark());
        let current = self.game.current();
        let mut moves = div()
            .id("notation-scroll")
            .track_scroll(&self.notation_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .p_2()
            .gap_1();

        if self.game.children(0).is_empty() {
            moves = moves.child(
                div()
                    .p_3()
                    .text_sm()
                    .text_color(colors.muted)
                    .child("No moves yet"),
            );
        }

        let line = self.game.active_line();
        let root = self.game.root_position();
        let offset = usize::from(root.turn() == Color::Black);
        let first_number = u64::from(root.fullmoves().get());
        let move_at = |slot: usize| {
            let index = slot.checked_sub(offset)?;
            let id = *line.get(index)?;
            let parent = if index == 0 { 0 } else { line[index - 1] };
            Some((parent, id))
        };
        let row_count = if line.is_empty() {
            0
        } else {
            (line.len() + offset).div_ceil(2)
        };
        for turn in 0..row_count {
            let mut row = div()
                .flex()
                .flex_shrink_0()
                .items_start()
                .py_1()
                .gap_1()
                .child(
                    div()
                        .w(px(32.))
                        .flex_shrink_0()
                        .py_1()
                        .text_sm()
                        .text_color(colors.muted)
                        .child(format!("{}.", first_number + turn as u64)),
                );
            if turn.is_multiple_of(2) {
                row = row.bg(colors.raised);
            }
            for slot in [turn * 2, turn * 2 + 1] {
                row = row.child(if let Some((parent, id)) = move_at(slot) {
                    self.move_column(parent, id, cx)
                } else {
                    div().flex_1().min_w_0()
                });
            }
            moves = moves.child(row);
        }

        let comment = self.game.comment();
        let controls = [
            ("game-start", "«", Some(0).filter(|&id| id != current)),
            ("game-previous", "‹", self.game.previous()),
            ("game-next", "›", self.game.next()),
            (
                "game-end",
                "»",
                Some(self.game.end()).filter(|&id| id != current),
            ),
        ];
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(colors.panel)
            .border_1()
            .border_color(colors.border)
            .rounded_md()
            .overflow_hidden()
            .child(
                div()
                    .h(px(36.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px_3()
                    .bg(colors.raised)
                    .border_b_1()
                    .border_color(colors.border)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child("Moves")
                    .child(div().flex_1())
                    .child(
                        Button::new("copy-fen")
                            .ghost()
                            .label("Copy FEN")
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.copy_fen(cx);
                            })),
                    )
                    .child(
                        Button::new("paste-fen")
                            .ghost()
                            .label("Paste FEN")
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.paste_fen(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .gap_1()
                    .px_2()
                    .border_b_1()
                    .border_color(colors.border)
                    .child(
                        Button::new("copy-pgn")
                            .ghost()
                            .label("Copy PGN")
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.copy_pgn(cx);
                            })),
                    )
                    .child(
                        Button::new("paste-pgn")
                            .ghost()
                            .label("Paste PGN")
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.paste_pgn(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .px_2()
                    .py_1()
                    .gap_1()
                    .border_b_1()
                    .border_color(colors.border)
                    .text_xs()
                    .text_color(colors.muted)
                    .child(div().w(px(32.)).flex_shrink_0().child("#"))
                    .child(div().flex_1().child("White"))
                    .child(div().flex_1().child("Black")),
            )
            .child(moves)
            .when(!comment.is_empty(), |panel| {
                panel.child(
                    div()
                        .id("move-comment")
                        .max_h(px(88.))
                        .overflow_y_scroll()
                        .flex_shrink_0()
                        .p_2()
                        .border_t_1()
                        .border_color(colors.border)
                        .text_sm()
                        .text_color(colors.muted)
                        .child(comment),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .justify_center()
                    .gap_1()
                    .p_1()
                    .border_t_1()
                    .border_color(colors.border)
                    .children(controls.map(|(key, label, target)| {
                        let button = div()
                            .id(key)
                            .flex_1()
                            .h(px(32.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_sm()
                            .bg(colors.raised)
                            .border_1()
                            .border_color(colors.border)
                            .text_lg()
                            .child(label);
                        if let Some(id) = target {
                            button
                                .cursor_pointer()
                                .text_color(colors.text)
                                .hover(|style| style.bg(colors.selection))
                                .on_click(cx.listener(move |shell, _, _, cx| {
                                    shell.go_to_move(id, cx);
                                }))
                        } else {
                            button.text_color(colors.muted)
                        }
                    })),
            )
    }

    pub(crate) fn render(&self, window: &Window, cx: &Context<Shell>) -> Div {
        let colors = Palette::new(cx.theme().is_dark());
        let viewport = window.viewport_size();
        // Use the available content width, not the entire window, to split the workspace.
        let content_width = viewport.width - px(RAIL_WIDTH + WORKSPACE_PADDING * 2. + PANEL_GAP);
        let board_width = (content_width * self.board_split).min(content_width - px(264.));
        let panel_width = content_width - board_width;
        let board_height = viewport.height
            - px(TAB_HEIGHT + FOOTER_HEIGHT + WORKSPACE_PADDING * 2. + 36. + 28. + 16.);
        let side = board_width.min(board_height).max(px(0.));
        let position = self.game.position();
        let checkmate = position.is_checkmate();
        let in_check = position.is_check();
        let status = match (checkmate, in_check, position.turn()) {
            (true, _, Color::White) => "Checkmate # · Black wins",
            (true, _, Color::Black) => "Checkmate # · White wins",
            (false, true, Color::White) => "Check + · White to move",
            (false, true, Color::Black) => "Check + · Black to move",
            (false, false, Color::White) => "White to move",
            (false, false, Color::Black) => "Black to move",
        };
        let status = if position.is_stalemate() {
            "Stalemate · Draw"
        } else if position.is_insufficient_material() {
            "Draw · Insufficient material"
        } else {
            status
        };
        let status = if self.pending_promotion.is_some() {
            "Choose a piece · Esc to cancel"
        } else {
            status
        };
        let status_color = if in_check {
            if cx.theme().is_dark() {
                rgb(0xff9a91).into()
            } else {
                rgb(0xa32d36).into()
            }
        } else {
            colors.muted
        };

        let toolbar = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .h(px(36.))
            .flex_shrink_0()
            .child(
                div()
                    .text_sm()
                    .text_color(colors.muted)
                    .child("Standard chess"),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(Button::new("new-game").ghost().label("New board").on_click(
                        cx.listener(|shell, _, _, cx| {
                            shell.new_analysis(cx);
                        }),
                    ))
                    .child(
                        Button::new("flip-board")
                            .ghost()
                            .label("Flip board")
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.flip_board(cx);
                            })),
                    ),
            );

        // Keep board controls and status next to the board at every window size.
        let board_column = div()
            .w(board_width)
            .flex_shrink_0()
            .min_w_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(side)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(toolbar)
                    .child(self.board(side, checkmate, cx))
                    .child(
                        div()
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .text_color(status_color)
                            .child(
                                div()
                                    .size(px(12.))
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(colors.muted)
                                    .bg(match position.turn() {
                                        Color::White => rgb(0xf1f1f1),
                                        Color::Black => rgb(0x333333),
                                    }),
                            )
                            .child(status),
                    ),
            );

        let panel_height =
            viewport.height - px(TAB_HEIGHT + FOOTER_HEIGHT + WORKSPACE_PADDING * 2. + PANEL_GAP);
        let tools_height = panel_height * self.tools_split;
        let panels = div()
            .w(panel_width)
            .flex_shrink_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(div().h(tools_height).flex_shrink_0().child(self.tools(cx)))
            .child(
                div()
                    .id("tools-divider")
                    .h(px(PANEL_GAP))
                    .flex_shrink_0()
                    .cursor_row_resize()
                    .hover(|style| style.bg(colors.accent))
                    .on_drag(ToolsSplit, |_, _, _, cx| cx.new(|_| ResizePreview)),
            )
            .child(self.notation(cx))
            .on_drag_move(cx.listener(|shell, e: &DragMoveEvent<ToolsSplit>, _, cx| {
                let fraction = f32::from(e.event.position.y - e.bounds.top())
                    / f32::from(e.bounds.size.height).max(1.);
                shell.resize_tools_split(fraction, cx);
            }));

        div()
            .size_full()
            .flex()
            .child(board_column)
            .child(
                div()
                    .id("board-divider")
                    .w(px(PANEL_GAP))
                    .flex_shrink_0()
                    .cursor_col_resize()
                    .hover(|style| style.bg(colors.accent))
                    .on_drag(BoardSplit, |_, _, _, cx| cx.new(|_| ResizePreview)),
            )
            .child(panels)
            .on_drag_move(cx.listener(|shell, e: &DragMoveEvent<BoardSplit>, _, cx| {
                let fraction = f32::from(e.event.position.x - e.bounds.left())
                    / (f32::from(e.bounds.size.width) - PANEL_GAP).max(1.);
                shell.resize_board_split(fraction, cx);
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Workspace, display_square, promotion_choice};
    use shakmaty::{Role, Square};

    #[test]
    fn promotion_choices_extend_inward_in_both_orientations() {
        for flipped in [false, true] {
            for target in [Square::A8, Square::H1] {
                let row = if display_square(0, 0, flipped).to_usize() / 8 == target.to_usize() / 8 {
                    0
                } else {
                    7
                };
                let col = if display_square(row, 0, flipped) == target {
                    0
                } else {
                    7
                };
                for (offset, role) in [Role::Queen, Role::Knight, Role::Rook, Role::Bishop]
                    .into_iter()
                    .enumerate()
                {
                    let r = if row == 0 {
                        offset as u32
                    } else {
                        7 - offset as u32
                    };
                    assert_eq!(
                        promotion_choice(target, display_square(r, col, flipped)),
                        Some(role)
                    );
                }
            }
        }
        assert_eq!(promotion_choice(Square::A8, Square::B8), None);
        assert_eq!(promotion_choice(Square::A8, Square::A4), None);
    }

    #[test]
    fn history_shortcuts_restore_the_expected_positions() {
        let mut workspace = Workspace::new();
        workspace.click_square(Square::E2);
        workspace.click_square(Square::E4);
        workspace.click_square(Square::E7);
        workspace.click_square(Square::E5);
        assert_eq!(workspace.game.current_ply(), 2);

        assert!(workspace.history_key("left"));
        assert_eq!(workspace.game.current_ply(), 1);
        assert!(workspace.history_key("home"));
        assert_eq!(workspace.game.current_ply(), 0);
        assert!(workspace.history_key("right"));
        assert_eq!(workspace.game.current_ply(), 1);
        assert!(workspace.history_key("end"));
        assert_eq!(workspace.game.current_ply(), 2);
        assert!(!workspace.history_key("a"));
    }

    #[test]
    fn display_orientation_matches_chess_coordinates() {
        assert_eq!(display_square(0, 0, false), Square::A8);
        assert_eq!(display_square(7, 7, false), Square::H1);
        assert_eq!(display_square(0, 0, true), Square::H1);
        assert_eq!(display_square(7, 7, true), Square::A8);
    }
}
