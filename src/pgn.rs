// SPDX-License-Identifier: GPL-3.0-or-later

//! PGN import via pgn-reader; export from the existing typed game tree.
//! The first child remains the main line even when another line is selected.

use std::{collections::BTreeMap, fmt::Write, ops::ControlFlow};

use pgn_reader::{Nag, RawComment, RawTag, Reader, Skip, Visitor};
use shakmaty::{Color, EnPassantMode, Outcome, Position, fen::Fen, san::SanPlus};

use super::{Annotation, Game, NodeId};

const MAX_CLIPBOARD_BYTES: usize = 512 * 1024;
const MAX_NODES: usize = 8192;
const MAX_VARIATION_DEPTH: usize = 128;

type Tags = BTreeMap<String, String>;
type ImportResult = Result<Game, &'static str>;

struct ImportState {
    game: Game,
    variations: Vec<NodeId>,
    before_move: bool,
    leading_comments: Vec<String>,
    outcome: Option<Outcome>,
    moves: usize,
}

struct Importer;

impl Visitor for Importer {
    type Tags = Tags;
    type Movetext = ImportState;
    type Output = ImportResult;

    fn begin_tags(&mut self) -> ControlFlow<Self::Output, Tags> {
        ControlFlow::Continue(Tags::new())
    }

    fn tag(
        &mut self,
        tags: &mut Tags,
        name: &[u8],
        value: RawTag<'_>,
    ) -> ControlFlow<Self::Output> {
        tags.insert(
            String::from_utf8_lossy(name).into_owned(),
            value.decode_utf8_lossy().into_owned(),
        );
        ControlFlow::Continue(())
    }

    fn begin_movetext(&mut self, tags: Tags) -> ControlFlow<Self::Output, ImportState> {
        if tags.get("Variant").is_some_and(|variant| {
            !matches!(
                variant.to_ascii_lowercase().as_str(),
                "standard" | "chess" | "normal"
            )
        }) {
            return ControlFlow::Break(Err("Only standard chess is supported"));
        }
        let mut game = if let Some(fen) = tags.get("FEN") {
            match Game::from_fen(fen) {
                Ok(game) => game,
                Err(error) => return ControlFlow::Break(Err(error)),
            }
        } else if tags.get("SetUp").is_some_and(|value| value == "1") {
            return ControlFlow::Break(Err("PGN is missing its initial FEN"));
        } else {
            Game::default()
        };
        game.tags = tags;
        ControlFlow::Continue(ImportState {
            game,
            variations: Vec::new(),
            before_move: true,
            leading_comments: Vec::new(),
            outcome: None,
            moves: 0,
        })
    }

    fn san(&mut self, state: &mut ImportState, san: SanPlus) -> ControlFlow<Self::Output> {
        if state.moves >= MAX_NODES {
            return ControlFlow::Break(Err("PGN exceeds the analysis move limit"));
        }
        let Ok(m) = san.san.to_move(state.game.position()) else {
            return ControlFlow::Break(Err("PGN contains an illegal or ambiguous move"));
        };
        state.game.play_move(m);
        state.moves += 1;
        if !state.leading_comments.is_empty() {
            state.game.nodes[state.game.current]
                .before
                .append(&mut state.leading_comments);
        }
        state.before_move = false;
        ControlFlow::Continue(())
    }

    fn comment(
        &mut self,
        state: &mut ImportState,
        comment: RawComment<'_>,
    ) -> ControlFlow<Self::Output> {
        let text = String::from_utf8_lossy(comment.as_bytes()).into_owned();
        if state.before_move && !state.variations.is_empty() {
            state.leading_comments.push(text);
        } else {
            state.game.nodes[state.game.current]
                .annotations
                .push(Annotation::Comment(text));
        }
        ControlFlow::Continue(())
    }

    fn nag(&mut self, state: &mut ImportState, nag: Nag) -> ControlFlow<Self::Output> {
        if state.before_move {
            return ControlFlow::Break(Err("PGN annotation has no preceding move"));
        }
        state.game.nodes[state.game.current]
            .annotations
            .push(Annotation::Nag(nag.0));
        ControlFlow::Continue(())
    }

    fn begin_variation(&mut self, state: &mut ImportState) -> ControlFlow<Self::Output, Skip> {
        if state.before_move || state.variations.len() >= MAX_VARIATION_DEPTH {
            return ControlFlow::Break(Err("Invalid or excessively nested PGN variation"));
        }
        let Some(parent) = state.game.previous() else {
            return ControlFlow::Break(Err("PGN variation has no preceding move"));
        };
        state.variations.push(state.game.current());
        state.game.go_to(parent);
        state.before_move = true;
        ControlFlow::Continue(Skip(false))
    }

    fn end_variation(&mut self, state: &mut ImportState) -> ControlFlow<Self::Output> {
        let Some(resume) = state.variations.pop() else {
            return ControlFlow::Break(Err("PGN has an unmatched closing parenthesis"));
        };
        if state.before_move {
            return ControlFlow::Break(Err("PGN contains an empty variation"));
        }
        state.game.go_to(resume);
        state.before_move = false;
        ControlFlow::Continue(())
    }

    fn outcome(&mut self, state: &mut ImportState, outcome: Outcome) -> ControlFlow<Self::Output> {
        if state.variations.is_empty() {
            state.outcome = Some(outcome);
        }
        ControlFlow::Continue(())
    }

    fn end_game(&mut self, mut state: ImportState) -> ImportResult {
        if !state.variations.is_empty() {
            return Err("PGN contains an unclosed variation");
        }
        if state.moves == 0 && state.game.tags.is_empty() {
            return Err("No PGN game found");
        }
        let result = state.outcome.or_else(|| {
            state
                .game
                .tags
                .get("Result")
                .and_then(|value| value.parse().ok())
        });
        state.game.imported_result = result.map(|outcome| (state.game.current(), outcome));
        state.game.go_to(0);
        Ok(state.game)
    }
}

enum ExportEvent {
    Continue(NodeId),
    Move(NodeId),
    Token(&'static str),
}

fn write_tag(output: &mut String, name: &str, value: &str) {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['\r', '\n'], " ");
    let _ = writeln!(output, "[{name} \"{escaped}\"]");
}

fn write_comment(output: &mut String, comment: &str) {
    let _ = write!(output, "{{{}}} ", comment.replace('}', "]"));
}

fn write_annotations(output: &mut String, annotations: &[Annotation]) {
    for annotation in annotations {
        match annotation {
            Annotation::Comment(text) => write_comment(output, text),
            Annotation::Nag(nag) => {
                let _ = write!(output, "${nag} ");
            }
        }
    }
}

impl Game {
    pub(crate) fn from_pgn(text: &str) -> ImportResult {
        if text.len() > MAX_CLIPBOARD_BYTES {
            return Err("PGN is too large for clipboard import");
        }
        let mut reader = Reader::new(text.trim_start_matches('\u{feff}').as_bytes());
        let game = reader
            .read_game(&mut Importer)
            .map_err(|_| "Could not read PGN")?
            .ok_or("No PGN game found")??;
        if reader
            .read_game(&mut Importer)
            .map_err(|_| "Could not read PGN")?
            .is_some()
        {
            return Err("Paste one PGN game at a time");
        }
        Ok(game)
    }

    pub(crate) fn to_pgn(&self) -> String {
        let mut end = 0;
        while let Some(&next) = self.nodes[end].children.first() {
            end = next;
        }
        let result = self
            .imported_result
            .filter(|&(id, _)| id == end)
            .map_or_else(
                || self.nodes[end].position.outcome(),
                |(_, outcome)| outcome,
            );
        let mut output = String::new();
        const STANDARD_TAGS: [(&str, &str); 7] = [
            ("Event", "?"),
            ("Site", "?"),
            ("Date", "????.??.??"),
            ("Round", "?"),
            ("White", "?"),
            ("Black", "?"),
            ("Result", "*"),
        ];
        for (name, default) in STANDARD_TAGS {
            let value = if name == "Result" {
                result.as_str()
            } else {
                self.tags.get(name).map_or(default, String::as_str)
            };
            write_tag(&mut output, name, value);
        }
        if self.has_custom_root() {
            let fen = Fen::from_position(self.root_position(), EnPassantMode::Always);
            write_tag(&mut output, "SetUp", "1");
            write_tag(&mut output, "FEN", &fen.to_string());
        }
        for (name, value) in &self.tags {
            if name != "FEN"
                && name != "SetUp"
                && !STANDARD_TAGS.iter().any(|&(standard, _)| standard == name)
            {
                write_tag(&mut output, name, value);
            }
        }
        output.push('\n');
        write_annotations(&mut output, &self.nodes[0].annotations);

        // Iterative traversal avoids stack overflow on long games.
        let mut stack = vec![ExportEvent::Continue(0)];
        while let Some(event) = stack.pop() {
            match event {
                ExportEvent::Continue(parent) => {
                    let Some((&main, alternatives)) = self.nodes[parent].children.split_first()
                    else {
                        continue;
                    };
                    stack.push(ExportEvent::Continue(main));
                    for &alternative in alternatives.iter().rev() {
                        stack.push(ExportEvent::Token(") "));
                        stack.push(ExportEvent::Continue(alternative));
                        stack.push(ExportEvent::Move(alternative));
                        stack.push(ExportEvent::Token("( "));
                    }
                    stack.push(ExportEvent::Move(main));
                }
                ExportEvent::Move(id) => {
                    let node = &self.nodes[id];
                    let parent = &self.nodes[node.parent.expect("non-root move")].position;
                    let dots = if parent.turn() == Color::White {
                        "."
                    } else {
                        "..."
                    };
                    let _ = write!(output, "{}{dots} ", parent.fullmoves());
                    for comment in &node.before {
                        write_comment(&mut output, comment);
                    }
                    let _ = write!(output, "{} ", node.san.expect("non-root move"));
                    write_annotations(&mut output, &node.annotations);
                }
                ExportEvent::Token(token) => output.push_str(token),
            }
        }
        output.push_str(result.as_str());
        output.push('\n');
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shakmaty::Square;

    #[test]
    fn nested_variations_annotations_and_headers_round_trip() {
        let text = "[White \"Alice\"]\n[Black \"Bob\"]\n[Result \"1-0\"]\n\n{start} 1. e4 $1 e5 (1... c5 {Sicilian} 2. Nf3 (2. Nc3) d6) 2. Nf3 1-0";
        let mut game = Game::from_pgn(text).unwrap();
        assert_eq!(game.current(), 0);
        assert_eq!(game.comment(), "start");
        let e4 = game.next().unwrap();
        assert_eq!(game.children(e4).len(), 2);
        assert_eq!(game.move_glyphs(e4), "!");
        let sicilian = game.children(e4)[1];
        game.go_to(sicilian);
        assert_eq!(game.comment(), "Sicilian");
        assert_eq!(game.children(sicilian).len(), 2);
        let exported = game.to_pgn();
        assert!(exported.contains("[White \"Alice\"]"));
        assert!(exported.contains("[Result \"1-0\"]"));
        assert!(exported.contains("$1"));
        assert!(exported.contains("{Sicilian}"));
        let restored = Game::from_pgn(&exported).unwrap();
        assert_eq!(restored.to_pgn(), exported);
        assert_eq!(restored.active_line().len(), 3);
    }

    #[test]
    fn custom_initial_position_and_move_number_round_trip() {
        let text = "[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/4p3/K7 b - - 0 42\"]\n\n42... e1=Q+ *";
        let game = Game::from_pgn(text).unwrap();
        let exported = game.to_pgn();
        assert!(exported.contains("42... e1=Q+"));
        let mut restored = Game::from_pgn(&exported).unwrap();
        restored.go_to(restored.end());
        assert!(restored.position().board().piece_at(Square::E1).is_some());
    }

    #[test]
    fn starting_board_with_custom_move_counters_is_preserved() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 8 12";
        let game = Game::from_fen(fen).unwrap();
        assert!(game.has_content());
        assert_eq!(Game::from_pgn(&game.to_pgn()).unwrap().fen(), fen);
    }

    #[test]
    fn illegal_moves_and_multiple_games_are_rejected() {
        assert!(Game::from_pgn("1. e5 *").is_err());
        assert!(Game::from_pgn("1. e4 *\n\n[Event \"Second\"]\n\n1. d4 *").is_err());
        assert!(Game::from_pgn("[Variant \"Atomic\"]\n\n1. e4 *").is_err());
    }
}
