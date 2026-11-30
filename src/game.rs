use crate::board::{file_of, rank_of, square, Board, Color, PieceKind, Square};
use crate::moves::{apply_move_to_board, is_square_attacked, legal_moves, CastlingRights, Move};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    InProgress,
    Checkmate(Color), // color that WON
    Stalemate,
    DrawFiftyMoveRule,
}

pub struct GameState {
    pub board: Board,
    pub side_to_move: Color,
    pub castling: CastlingRights,
    pub en_passant: Option<Square>,
    pub halfmove_clock: u32,
    pub fullmove_number: u32,
}

impl GameState {
    pub fn new() -> GameState {
        GameState {
            board: Board::starting_position(),
            side_to_move: Color::White,
            castling: CastlingRights::all(),
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        legal_moves(&self.board, self.side_to_move, &self.castling, self.en_passant)
    }

    pub fn is_in_check(&self) -> bool {
        match self.board.find_king(self.side_to_move) {
            Some(king_sq) => is_square_attacked(&self.board, king_sq, self.side_to_move.opposite()),
            None => false,
        }
    }

    /// Applies a legal move (caller must ensure it came from `legal_moves`)
    /// and updates castling rights, en passant target, and move counters.
    pub fn make_move(&mut self, mv: &Move) {
        let moving_piece = self.board.piece_at(mv.from);
        let is_capture = self.board.piece_at(mv.to).is_some() || mv.is_en_passant;
        let is_pawn_move = matches!(moving_piece, Some(p) if p.kind == PieceKind::Pawn);

        self.board = apply_move_to_board(&self.board, mv);
        self.update_castling_rights(mv);
        self.en_passant = pawn_double_push_target(mv, moving_piece.map(|p| p.kind));

        self.halfmove_clock = if is_capture || is_pawn_move {
            0
        } else {
            self.halfmove_clock + 1
        };

        if self.side_to_move == Color::Black {
            self.fullmove_number += 1;
        }
        self.side_to_move = self.side_to_move.opposite();
    }

    fn update_castling_rights(&mut self, mv: &Move) {
        let revoke = |sq: Square, castling: &mut CastlingRights| {
            match sq {
                4 => {
                    castling.white_kingside = false;
                    castling.white_queenside = false;
                }
                60 => {
                    castling.black_kingside = false;
                    castling.black_queenside = false;
                }
                0 => castling.white_queenside = false,
                7 => castling.white_kingside = false,
                56 => castling.black_queenside = false,
                63 => castling.black_kingside = false,
                _ => {}
            }
        };
        revoke(mv.from, &mut self.castling);
        revoke(mv.to, &mut self.castling);
    }

    pub fn outcome(&self) -> Outcome {
        if self.halfmove_clock >= 100 {
            return Outcome::DrawFiftyMoveRule;
        }
        if !self.legal_moves().is_empty() {
            return Outcome::InProgress;
        }
        if self.is_in_check() {
            Outcome::Checkmate(self.side_to_move.opposite())
        } else {
            Outcome::Stalemate
        }
    }
}

impl Default for GameState {
    fn default() -> Self {
        GameState::new()
    }
}

fn pawn_double_push_target(mv: &Move, moved_kind: Option<PieceKind>) -> Option<Square> {
    if moved_kind != Some(PieceKind::Pawn) {
        return None;
    }
    let from_rank = rank_of(mv.from) as i8;
    let to_rank = rank_of(mv.to) as i8;
    if (from_rank - to_rank).abs() == 2 {
        let mid_rank = ((from_rank + to_rank) / 2) as u8;
        Some(square(file_of(mv.from), mid_rank))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::parse_square;

    fn find_move(state: &GameState, from: &str, to: &str) -> Move {
        let from_sq = parse_square(from).unwrap();
        let to_sq = parse_square(to).unwrap();
        state
            .legal_moves()
            .into_iter()
            .find(|m| m.from == from_sq && m.to == to_sq)
            .unwrap_or_else(|| panic!("expected {from}{to} to be legal"))
    }

    #[test]
    fn fools_mate_ends_in_checkmate_for_black() {
        // 1. f3 e5 2. g4 Qh4#
        let mut state = GameState::new();
        state.make_move(&find_move(&state, "f2", "f3"));
        state.make_move(&find_move(&state, "e7", "e5"));
        state.make_move(&find_move(&state, "g2", "g4"));
        state.make_move(&find_move(&state, "d8", "h4"));

        assert_eq!(state.outcome(), Outcome::Checkmate(Color::Black));
    }

    #[test]
    fn starting_position_has_no_outcome_yet() {
        let state = GameState::new();
        assert_eq!(state.outcome(), Outcome::InProgress);
        assert!(!state.is_in_check());
    }
}
