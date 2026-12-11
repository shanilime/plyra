// SPDX-License-Identifier: GPL-3.0-or-later

use shakmaty::{Bitboard, Chess, Position, Role, Square, uci::UciMove};

/// Standard chess state, independent of the GUI.
#[derive(Default)]
pub(crate) struct Game {
    position: Chess,
    last_move: Option<(Square, Square)>,
}

impl Game {
    pub(crate) fn position(&self) -> &Chess {
        &self.position
    }

    pub(crate) fn last_move(&self) -> Option<(Square, Square)> {
        self.last_move
    }

    pub(crate) fn legal_targets(&self, from: Square) -> Bitboard {
        let mut targets = Bitboard::EMPTY;
        for m in self.position.legal_moves() {
            if let UciMove::Normal {
                from: origin, to, ..
            } = UciMove::from_standard(m)
                && origin == from
            {
                targets.add(to);
            }
        }
        targets
    }

    pub(crate) fn needs_promotion(&self, from: Square, to: Square) -> bool {
        self.find_move(from, to, Some(Role::Queen)).is_some()
    }

    fn find_move(
        &self,
        from: Square,
        to: Square,
        promotion: Option<Role>,
    ) -> Option<shakmaty::Move> {
        let input = UciMove::Normal {
            from,
            to,
            promotion,
        };
        // Match the exact legal move, including its promotion role. Some UCI
        // conversions accept an irrelevant promotion suffix on special moves.
        self.position
            .legal_moves()
            .into_iter()
            .find(|&m| UciMove::from_standard(m) == input)
    }

    pub(crate) fn play(&mut self, from: Square, to: Square, promotion: Option<Role>) -> bool {
        let Some(m) = self.find_move(from, to, promotion) else {
            return false;
        };

        // The move was selected from Shakmaty's legal move list.
        self.position.play_unchecked(m);
        self.last_move = Some((from, to));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shakmaty::{CastlingMode, Color, fen::Fen};

    fn game_at(fen: &str) -> Game {
        Game {
            position: fen
                .parse::<Fen>()
                .unwrap()
                .into_position(CastlingMode::Standard)
                .unwrap(),
            last_move: None,
        }
    }

    #[test]
    fn starting_position_and_turn_order() {
        let mut game = Game::default();
        assert_eq!(game.position().legal_moves().len(), 20);
        assert!(game.legal_targets(Square::E2).contains(Square::E4));
        assert!(!game.legal_targets(Square::E2).contains(Square::E5));
        assert!(!game.play(Square::E7, Square::E5, None));
        assert!(!game.play(Square::E2, Square::E5, None));
        assert!(!game.needs_promotion(Square::E2, Square::E4));
        assert!(!game.play(Square::E2, Square::E4, Some(Role::Queen)));
        assert!(game.play(Square::E2, Square::E4, None));
        assert_eq!(game.position().turn(), Color::Black);
        assert_eq!(game.last_move(), Some((Square::E2, Square::E4)));
        assert!(game.position().board().piece_at(Square::E2).is_none());
        assert_eq!(
            game.position().board().piece_at(Square::E4).unwrap().role,
            Role::Pawn
        );
    }

    #[test]
    fn en_passant_removes_the_captured_pawn() {
        let mut game = Game::default();
        for (from, to) in [
            (Square::E2, Square::E4),
            (Square::A7, Square::A6),
            (Square::E4, Square::E5),
            (Square::D7, Square::D5),
        ] {
            assert!(game.play(from, to, None));
        }
        assert!(game.legal_targets(Square::E5).contains(Square::D6));
        assert!(!game.needs_promotion(Square::E5, Square::D6));
        assert!(!game.play(Square::E5, Square::D6, Some(Role::Queen)));
        assert!(game.play(Square::E5, Square::D6, None));
        assert!(game.position().board().piece_at(Square::D5).is_none());
        assert!(game.position().board().piece_at(Square::D6).is_some());
    }

    #[test]
    fn black_en_passant_is_not_promotion() {
        let mut game = game_at("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1");
        assert!(!game.needs_promotion(Square::D4, Square::E3));
        assert!(!game.play(Square::D4, Square::E3, Some(Role::Queen)));
        assert!(game.play(Square::D4, Square::E3, None));
        assert!(game.position().board().piece_at(Square::E4).is_none());
    }

    #[test]
    fn castling_uses_the_kings_destination() {
        let mut game = game_at("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        assert!(game.legal_targets(Square::E1).contains(Square::G1));
        assert!(!game.needs_promotion(Square::E1, Square::G1));
        assert!(!game.play(Square::E1, Square::G1, Some(Role::Queen)));
        assert!(game.play(Square::E1, Square::G1, None));
        let board = game.position().board();
        assert_eq!(board.piece_at(Square::G1).unwrap().role, Role::King);
        assert_eq!(board.piece_at(Square::F1).unwrap().role, Role::Rook);
        assert!(board.piece_at(Square::H1).is_none());
    }

    #[test]
    fn promotion_requires_an_explicit_role() {
        let mut game = game_at("4k3/P7/8/8/8/8/8/4K3 w - - 0 1");
        assert!(game.needs_promotion(Square::A7, Square::A8));
        assert!(!game.play(Square::A7, Square::A8, None));
        assert!(game.play(Square::A7, Square::A8, Some(Role::Knight)));
        assert_eq!(
            game.position().board().piece_at(Square::A8).unwrap().role,
            Role::Knight
        );
    }

    #[test]
    fn double_check_identifies_both_attackers_and_clears_after_escape() {
        let mut game = game_at("k3r3/8/8/8/1b6/8/8/4K3 w - - 0 1");
        let checkers = game.position().checkers();
        assert_eq!(checkers.count(), 2);
        assert!(checkers.contains(Square::E8));
        assert!(checkers.contains(Square::B4));
        assert!(game.position().our(Role::King).contains(Square::E1));
        assert!(!game.position().is_checkmate());
        assert!(game.play(Square::E1, Square::F1, None));
        assert!(game.position().checkers().is_empty());
    }

    #[test]
    fn fools_mate_identifies_the_attacker_and_winner() {
        let mut game = Game::default();
        for (from, to) in [
            (Square::F2, Square::F3),
            (Square::E7, Square::E5),
            (Square::G2, Square::G4),
            (Square::D8, Square::H4),
        ] {
            assert!(game.play(from, to, None));
        }
        assert!(game.position().is_checkmate());
        assert_eq!(game.position().turn(), Color::White);
        assert!(game.position().checkers().contains(Square::H4));
        assert!(game.position().our(Role::King).contains(Square::E1));
        assert!(game.position().legal_moves().is_empty());
    }

    #[test]
    fn a_move_cannot_expose_its_own_king() {
        let mut game = game_at("k3r3/8/8/8/8/8/4R3/4K3 w - - 0 1");
        assert!(!game.legal_targets(Square::E2).contains(Square::D2));
        assert!(!game.play(Square::E2, Square::D2, None));
    }
}
