// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::component::{
    ActiveTheme, Disableable,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;
use shakmaty::{Bitboard, Color, Piece, Position, Role, Square};

use crate::{
    game::{Game, NodeId},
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

pub(crate) struct Workspace {
    flipped: bool,
    game: Game,
    selected: Option<Square>,
    pending_promotion: Option<(Square, Square)>,
}

impl Workspace {
    pub(crate) fn new() -> Self {
        Self {
            flipped: false,
            game: Game::default(),
            selected: None,
            pending_promotion: None,
        }
    }

    pub(crate) fn click_square(&mut self, square: Square) {
        if self.pending_promotion.is_some() {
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
            }
        }
    }

    pub(crate) fn promote(&mut self, role: Role) {
        if let Some((from, to)) = self.pending_promotion
            && self.game.play(from, to, Some(role))
        {
            self.pending_promotion = None;
            self.selected = None;
        }
    }

    pub(crate) fn cancel_promotion(&mut self) {
        self.pending_promotion = None;
    }

    pub(crate) fn go_to(&mut self, id: NodeId) {
        self.game.go_to(id);
        self.selected = None;
        self.pending_promotion = None;
    }

    pub(crate) fn reset(&mut self) {
        self.game = Game::default();
        self.selected = None;
        self.pending_promotion = None;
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
                let color = if king_in_check {
                    rgb(0xc84444)
                } else if checkers.contains(sq) {
                    rgb(0xd86a61)
                } else if self.selected == Some(sq) {
                    rgb(0xe4c75b)
                } else if is_last {
                    rgb(0xb7bd67)
                } else if sq.is_light() {
                    rgb(0xe0e4dd)
                } else {
                    rgb(0x779487)
                };
                let piece = position.board().piece_at(sq);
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

                if let Some(piece) = piece {
                    cell =
                        cell.child(img(SharedString::from(piece_path(piece))).size(square * 0.88));
                }
                if is_target {
                    let marker = if piece.is_some() {
                        div()
                            .absolute()
                            .size(square)
                            .rounded_full()
                            .border_4()
                            .border_color(rgb(0x506a57))
                    } else {
                        div()
                            .absolute()
                            .size(square * 0.24)
                            .rounded_full()
                            .bg(rgb(0x506a57))
                    };
                    cell = cell.child(marker);
                }
                if checkmate && king_in_check {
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
                    rgb(0x49685b)
                } else {
                    rgb(0xf0f3eb)
                };
                if col == 0 {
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
                if row == 7 {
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

    fn promotion_panel(color: Color, cx: &Context<Shell>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .border_1()
            .border_color(cx.theme().border)
            .rounded_md()
            .child("Choose promotion")
            .child(
                div().flex().gap_1().children(
                    [
                        ("promote-queen", Role::Queen),
                        ("promote-rook", Role::Rook),
                        ("promote-bishop", Role::Bishop),
                        ("promote-knight", Role::Knight),
                    ]
                    .map(|(id, role)| {
                        div()
                            .id(id)
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(48.))
                            .rounded_md()
                            .bg(cx.theme().muted)
                            .hover(|style| style.bg(cx.theme().border))
                            .cursor_pointer()
                            .child(
                                img(SharedString::from(piece_path(Piece { color, role })))
                                    .size(px(44.)),
                            )
                            .on_click(cx.listener(move |shell, _, _, cx| {
                                shell.promote(role, cx);
                            }))
                    }),
                ),
            )
            .child(
                Button::new("cancel-promotion")
                    .ghost()
                    .label("Cancel")
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.cancel_promotion(cx);
                    })),
            )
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

    fn notation(&self, cx: &Context<Shell>) -> Div {
        let theme = cx.theme();
        let current = self.game.current();
        let mut moves = div()
            .id("notation-scroll")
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
                    .text_color(theme.muted_foreground)
                    .child("No moves yet"),
            );
        }

        let mut parent = 0;
        for (ply, active) in self.game.active_line().into_iter().enumerate() {
            let number = if ply.is_multiple_of(2) {
                format!("{}.", ply / 2 + 1)
            } else {
                format!("{}...", ply / 2 + 1)
            };
            let mut row = div().flex().items_center().gap_1().child(
                div()
                    .w(px(42.))
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(number),
            );
            let mut choices = div().flex().flex_1().min_w_0().flex_wrap().gap_1();
            for &id in self.game.children(parent) {
                let san = self.game.san(id).expect("non-root move").to_string();
                let mut chip = div()
                    .id(ElementId::named_usize("notation-move", id))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.go_to_move(id, cx);
                    }));
                if id == current {
                    chip = chip.bg(theme.primary).text_color(theme.primary_foreground);
                } else if id == active {
                    chip = chip.bg(theme.muted);
                } else {
                    chip = chip
                        .border_1()
                        .border_color(theme.border)
                        .text_color(theme.muted_foreground);
                }
                choices = choices.child(chip.child(san));
            }
            row = row.child(choices);
            moves = moves.child(row);
            parent = active;
        }

        let controls = [
            ("game-start", "|<", Some(0).filter(|&id| id != current)),
            ("game-previous", "<", self.game.previous()),
            ("game-next", ">", self.game.next()),
            (
                "game-end",
                ">|",
                Some(self.game.end()).filter(|&id| id != current),
            ),
        ];
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .border_1()
            .border_color(theme.border)
            .rounded_md()
            .overflow_hidden()
            .child(
                div()
                    .h(px(36.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px_3()
                    .bg(theme.muted)
                    .border_b_1()
                    .border_color(theme.border)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child("Game notation"),
            )
            .child(moves)
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .justify_center()
                    .gap_1()
                    .p_1()
                    .border_t_1()
                    .border_color(theme.border)
                    .children(controls.map(|(key, label, target)| {
                        Button::new(key)
                            .ghost()
                            .label(label)
                            .disabled(target.is_none())
                            .on_click(cx.listener(move |shell, _, _, cx| {
                                if let Some(id) = target {
                                    shell.go_to_move(id, cx);
                                }
                            }))
                    })),
            )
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
        let status_color = if in_check {
            if theme.is_dark() {
                rgb(0xff9a91).into()
            } else {
                rgb(0xa32d36).into()
            }
        } else {
            theme.muted_foreground
        };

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
                    .child("Standard chess"),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(
                        Button::new("reset-game")
                            .ghost()
                            .label("New game")
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.reset_game(cx);
                            })),
                    )
                    .child(
                        Button::new("flip-board")
                            .ghost()
                            .label("Flip board")
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.flip_board(cx);
                            })),
                    ),
            );

        let board_area = div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .child(self.board(side, checkmate, cx));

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
                    .text_color(status_color)
                    .child(status),
            );

        let mut panels = div().w(px(292.)).flex_shrink_0().flex().flex_col().gap_3();
        if self.pending_promotion.is_some() {
            panels = panels.child(Self::promotion_panel(position.turn(), cx));
        }
        let panels = panels.child(self.notation(cx)).child(Self::panel(
            "Engine analysis",
            "No engine connected",
            cx,
        ));

        div()
            .size_full()
            .flex()
            .gap_3()
            .child(board_column)
            .child(panels)
    }
}

#[cfg(test)]
mod tests {
    use super::display_square;
    use shakmaty::Square;

    #[test]
    fn display_orientation_matches_chess_coordinates() {
        assert_eq!(display_square(0, 0, false), Square::A8);
        assert_eq!(display_square(7, 7, false), Square::H1);
        assert_eq!(display_square(0, 0, true), Square::H1);
        assert_eq!(display_square(7, 7, true), Square::A8);
    }
}
