// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use shakmaty::{
    Bitboard, CastlingMode, Chess, EnPassantMode, Move, Outcome, Position, Role, Square, fen::Fen,
    san::SanPlus, uci::UciMove,
};

#[path = "pgn.rs"]
mod pgn;

enum Annotation {
    Comment(String),
    Nag(u8),
}

/// A stable index into the analysis tree. Index zero is the root.
pub(crate) type NodeId = usize;

struct Node {
    position: Chess,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    preferred: usize,
    played: Option<UciMove>,
    san: Option<SanPlus>,
    before: Vec<String>,
    annotations: Vec<Annotation>,
}

/// A game tree independent of the GUI. A position snapshot makes navigation
/// constant-time, without reparsing FEN or replaying the game on every click.
pub(crate) struct Game {
    nodes: Vec<Node>,
    current: NodeId,
    tags: BTreeMap<String, String>,
    imported_result: Option<(NodeId, Outcome)>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new(Chess::default())
    }
}

impl Game {
    fn new(position: Chess) -> Self {
        Self {
            nodes: vec![Node {
                position,
                parent: None,
                children: Vec::new(),
                preferred: 0,
                played: None,
                san: None,
                before: Vec::new(),
                annotations: Vec::new(),
            }],
            current: 0,
            tags: BTreeMap::new(),
            imported_result: None,
        }
    }

    pub(crate) fn from_fen(text: &str) -> Result<Self, &'static str> {
        let fen = text.trim().parse::<Fen>().map_err(|_| "Invalid FEN")?;
        let position = fen
            .into_position(CastlingMode::Standard)
            .map_err(|_| "Illegal chess position")?;
        Ok(Self::new(position))
    }

    pub(crate) fn fen(&self) -> String {
        Fen::from_position(self.position(), EnPassantMode::Always).to_string()
    }

    pub(crate) fn root_position(&self) -> &Chess {
        &self.nodes[0].position
    }

    pub(crate) fn position(&self) -> &Chess {
        &self.nodes[self.current].position
    }

    pub(crate) fn current(&self) -> NodeId {
        self.current
    }

    pub(crate) fn current_ply(&self) -> usize {
        let mut ply = 0;
        let mut id = self.current;
        while let Some(parent) = self.nodes[id].parent {
            ply += 1;
            id = parent;
        }
        ply
    }

    pub(crate) fn last_move(&self) -> Option<(Square, Square)> {
        match self.nodes[self.current].played? {
            UciMove::Normal { from, to, .. } => Some((from, to)),
            _ => None,
        }
    }

    pub(crate) fn san(&self, id: NodeId) -> Option<SanPlus> {
        self.nodes[id].san
    }

    pub(crate) fn children(&self, id: NodeId) -> &[NodeId] {
        &self.nodes[id].children
    }

    pub(crate) fn previous(&self) -> Option<NodeId> {
        self.nodes[self.current].parent
    }

    pub(crate) fn next(&self) -> Option<NodeId> {
        self.preferred_child(self.current)
    }

    fn preferred_child(&self, id: NodeId) -> Option<NodeId> {
        let node = &self.nodes[id];
        node.children.get(node.preferred).copied()
    }

    pub(crate) fn active_line(&self) -> Vec<NodeId> {
        let mut line = Vec::new();
        let mut id = 0;
        while let Some(next) = self.preferred_child(id) {
            line.push(next);
            id = next;
        }
        line
    }

    pub(crate) fn end(&self) -> NodeId {
        let mut id = self.current;
        while let Some(next) = self.preferred_child(id) {
            id = next;
        }
        id
    }

    /// Keep the chosen continuation active when visiting a different branch.
    pub(crate) fn go_to(&mut self, id: NodeId) {
        if id >= self.nodes.len() {
            return;
        }
        self.current = id;
        let mut child = id;
        while let Some(parent) = self.nodes[child].parent {
            let node = &mut self.nodes[parent];
            node.preferred = node.children.iter().position(|&i| i == child).unwrap();
            child = parent;
        }
    }

    pub(crate) fn legal_targets(&self, from: Square) -> Bitboard {
        let mut targets = Bitboard::EMPTY;
        for m in self.position().legal_moves() {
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
        self.position()
            .legal_moves()
            .into_iter()
            .find(|&m| UciMove::from_standard(m) == input)
    }

    pub(crate) fn play(&mut self, from: Square, to: Square, promotion: Option<Role>) -> bool {
        let Some(m) = self.find_move(from, to, promotion) else {
            return false;
        };

        self.play_move(m);
        true
    }

    /// The caller has already checked legality using Shakmaty.
    fn play_move(&mut self, m: Move) {
        let played = UciMove::from_standard(m);
        let parent = self.current;
        if let Some(index) = self.nodes[parent]
            .children
            .iter()
            .position(|&id| self.nodes[id].played == Some(played))
        {
            self.nodes[parent].preferred = index;
            self.current = self.nodes[parent].children[index];
            return;
        }

        let mut position = self.position().clone();
        let san = SanPlus::from_move_and_play_unchecked(&mut position, m);
        let id = self.nodes.len();
        self.nodes.push(Node {
            position,
            parent: Some(parent),
            children: Vec::new(),
            preferred: 0,
            played: Some(played),
            san: Some(san),
            before: Vec::new(),
            annotations: Vec::new(),
        });
        let node = &mut self.nodes[parent];
        node.preferred = node.children.len();
        node.children.push(id);
        self.current = id;
    }

    pub(crate) fn has_content(&self) -> bool {
        !self.nodes[0].children.is_empty()
            || !self.tags.is_empty()
            || !self.nodes[0].annotations.is_empty()
            || self.has_custom_root()
    }

    fn has_custom_root(&self) -> bool {
        Fen::from_position(self.root_position(), EnPassantMode::Always)
            != Fen::from_position(&Chess::default(), EnPassantMode::Always)
    }

    pub(crate) fn comment(&self) -> String {
        let node = &self.nodes[self.current];
        node.before
            .iter()
            .map(String::as_str)
            .chain(
                node.annotations
                    .iter()
                    .filter_map(|annotation| match annotation {
                        Annotation::Comment(text) => Some(text.as_str()),
                        Annotation::Nag(_) => None,
                    }),
            )
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(crate) fn tag(&self, name: &str) -> &str {
        self.tags.get(name).map_or("?", String::as_str)
    }

    pub(crate) fn set_move_annotation(&mut self, nag: Option<u8>) {
        if self.current == 0 {
            return;
        }
        let annotations = &mut self.nodes[self.current].annotations;
        annotations.retain(|entry| !matches!(entry, Annotation::Nag(1..=6)));
        if let Some(nag @ 1..=6) = nag {
            annotations.push(Annotation::Nag(nag));
        }
    }

    pub(crate) fn move_glyphs(&self, id: NodeId) -> String {
        let mut glyphs = String::new();
        for annotation in &self.nodes[id].annotations {
            if let Annotation::Nag(nag) = annotation {
                glyphs.push_str(match nag {
                    1 => "!",
                    2 => "?",
                    3 => "!!",
                    4 => "??",
                    5 => "!?",
                    6 => "?!",
                    _ => continue,
                });
            }
        }
        glyphs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shakmaty::Color;

    fn game_at(fen: &str) -> Game {
        Game::new(
            fen.parse::<Fen>()
                .unwrap()
                .into_position(CastlingMode::Standard)
                .unwrap(),
        )
    }

    #[test]
    fn fen_round_trip_keeps_turn_castling_and_counters() {
        let text = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 17 42";
        let mut game = Game::from_fen(text).unwrap();
        assert_eq!(game.fen(), text);
        assert_eq!(game.root_position().fullmoves().get(), 42);
        assert_eq!(game.position().turn(), Color::Black);
        assert!(game.play(Square::E8, Square::G8, None));
        assert_eq!(game.position().fullmoves().get(), 43);
        assert!(Game::from_fen("not a position").is_err());
        assert!(Game::from_fen("8/8/8/8/8/8/8/8 w - - 0 1").is_err());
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
        assert_eq!(game.san(game.current()).unwrap().to_string(), "Qh4#");
        assert_eq!(game.position().turn(), Color::White);
        assert!(game.position().checkers().contains(Square::H4));
        assert!(game.position().our(Role::King).contains(Square::E1));
        assert!(game.position().legal_moves().is_empty());
    }

    #[test]
    fn history_preserves_branches_and_reuses_existing_moves() {
        let mut game = Game::default();
        assert!(game.play(Square::E2, Square::E4, None));
        let e4 = game.current();
        assert_eq!(game.san(e4).unwrap().to_string(), "e4");
        assert!(game.play(Square::E7, Square::E5, None));
        let e5 = game.current();
        game.go_to(game.previous().unwrap());
        assert_eq!(game.current(), e4);
        assert!(game.play(Square::C7, Square::C5, None));
        let c5 = game.current();
        assert_eq!(game.children(e4), &[e5, c5]);
        assert_eq!(game.active_line(), vec![e4, c5]);
        game.go_to(0);
        assert_eq!(game.next(), Some(e4));
        assert_eq!(game.end(), c5);
        assert_eq!(game.last_move(), None);
        game.go_to(e5);
        assert_eq!(game.active_line(), vec![e4, e5]);
        assert!(game.position().board().piece_at(Square::E5).is_some());
        game.go_to(e4);
        assert!(game.play(Square::E7, Square::E5, None));
        assert_eq!(game.current(), e5);
        assert_eq!(game.children(e4).len(), 2);
    }

    #[test]
    fn a_move_cannot_expose_its_own_king() {
        let mut game = game_at("k3r3/8/8/8/8/8/4R3/4K3 w - - 0 1");
        assert!(!game.legal_targets(Square::E2).contains(Square::D2));
        assert!(!game.play(Square::E2, Square::D2, None));
    }
}
