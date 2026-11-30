use crate::board::{file_of, rank_of, square, square_in_bounds, Board, Color, Piece, PieceKind, Square};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<PieceKind>,
    pub is_en_passant: bool,
    pub is_castle_kingside: bool,
    pub is_castle_queenside: bool,
}

impl Move {
    fn quiet(from: Square, to: Square) -> Move {
        Move {
            from,
            to,
            promotion: None,
            is_en_passant: false,
            is_castle_kingside: false,
            is_castle_queenside: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CastlingRights {
    pub white_kingside: bool,
    pub white_queenside: bool,
    pub black_kingside: bool,
    pub black_queenside: bool,
}

impl CastlingRights {
    pub fn all() -> CastlingRights {
        CastlingRights {
            white_kingside: true,
            white_queenside: true,
            black_kingside: true,
            black_queenside: true,
        }
    }
}

const KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (1, 2), (2, 1), (2, -1), (1, -2),
    (-1, -2), (-2, -1), (-2, 1), (-1, 2),
];
const KING_OFFSETS: [(i8, i8); 8] = [
    (1, 0), (1, 1), (0, 1), (-1, 1),
    (-1, 0), (-1, -1), (0, -1), (1, -1),
];
const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const ROOK_DIRS: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// True if `sq` is attacked by any piece of color `by` on `board`.
/// Used both for check detection and for castling-through-check rules.
pub fn is_square_attacked(board: &Board, sq: Square, by: Color) -> bool {
    let f = file_of(sq) as i8;
    let r = rank_of(sq) as i8;

    // Pawn attacks: a pawn of color `by` attacks diagonally forward from its
    // own perspective, so we look one rank *behind* `sq` (from attacker's view).
    let pawn_rank_offset: i8 = if by == Color::White { -1 } else { 1 };
    for df in [-1, 1] {
        let pf = f + df;
        let pr = r + pawn_rank_offset;
        if square_in_bounds(pf, pr)
            && let Some(piece) = board.piece_at(square(pf as u8, pr as u8))
                && piece.color == by && piece.kind == PieceKind::Pawn {
                    return true;
                }
    }

    for (df, dr) in KNIGHT_OFFSETS {
        let nf = f + df;
        let nr = r + dr;
        if square_in_bounds(nf, nr)
            && let Some(piece) = board.piece_at(square(nf as u8, nr as u8))
                && piece.color == by && piece.kind == PieceKind::Knight {
                    return true;
                }
    }

    for (df, dr) in KING_OFFSETS {
        let nf = f + df;
        let nr = r + dr;
        if square_in_bounds(nf, nr)
            && let Some(piece) = board.piece_at(square(nf as u8, nr as u8))
                && piece.color == by && piece.kind == PieceKind::King {
                    return true;
                }
    }

    if ray_hits(board, f, r, &BISHOP_DIRS, by, &[PieceKind::Bishop, PieceKind::Queen]) {
        return true;
    }
    if ray_hits(board, f, r, &ROOK_DIRS, by, &[PieceKind::Rook, PieceKind::Queen]) {
        return true;
    }

    false
}

fn ray_hits(board: &Board, f: i8, r: i8, dirs: &[(i8, i8)], by: Color, kinds: &[PieceKind]) -> bool {
    for (df, dr) in dirs {
        let mut nf = f + df;
        let mut nr = r + dr;
        while square_in_bounds(nf, nr) {
            let sq = square(nf as u8, nr as u8);
            if let Some(piece) = board.piece_at(sq) {
                if piece.color == by && kinds.contains(&piece.kind) {
                    return true;
                }
                break;
            }
            nf += df;
            nr += dr;
        }
    }
    false
}

/// Pseudo-legal moves: obey piece movement rules but may leave the mover's
/// own king in check. Filtered down to legal moves by `legal_moves`.
pub fn pseudo_legal_moves(
    board: &Board,
    side: Color,
    castling: &CastlingRights,
    en_passant: Option<Square>,
) -> Vec<Move> {
    let mut moves = Vec::new();
    for sq in 0..64u8 {
        let Some(piece) = board.piece_at(sq) else { continue };
        if piece.color != side {
            continue;
        }
        match piece.kind {
            PieceKind::Pawn => gen_pawn_moves(board, sq, side, en_passant, &mut moves),
            PieceKind::Knight => gen_offset_moves(board, sq, side, &KNIGHT_OFFSETS, &mut moves),
            PieceKind::King => {
                gen_offset_moves(board, sq, side, &KING_OFFSETS, &mut moves);
                gen_castle_moves(board, sq, side, castling, &mut moves);
            }
            PieceKind::Bishop => gen_sliding_moves(board, sq, side, &BISHOP_DIRS, &mut moves),
            PieceKind::Rook => gen_sliding_moves(board, sq, side, &ROOK_DIRS, &mut moves),
            PieceKind::Queen => {
                gen_sliding_moves(board, sq, side, &BISHOP_DIRS, &mut moves);
                gen_sliding_moves(board, sq, side, &ROOK_DIRS, &mut moves);
            }
        }
    }
    moves
}

fn gen_offset_moves(board: &Board, from: Square, side: Color, offsets: &[(i8, i8)], out: &mut Vec<Move>) {
    let f = file_of(from) as i8;
    let r = rank_of(from) as i8;
    for (df, dr) in offsets {
        let nf = f + df;
        let nr = r + dr;
        if !square_in_bounds(nf, nr) {
            continue;
        }
        let to = square(nf as u8, nr as u8);
        match board.piece_at(to) {
            Some(target) if target.color == side => continue,
            _ => out.push(Move::quiet(from, to)),
        }
    }
}

fn gen_sliding_moves(board: &Board, from: Square, side: Color, dirs: &[(i8, i8)], out: &mut Vec<Move>) {
    let f = file_of(from) as i8;
    let r = rank_of(from) as i8;
    for (df, dr) in dirs {
        let mut nf = f + df;
        let mut nr = r + dr;
        while square_in_bounds(nf, nr) {
            let to = square(nf as u8, nr as u8);
            match board.piece_at(to) {
                Some(target) if target.color == side => break,
                Some(_) => {
                    out.push(Move::quiet(from, to));
                    break;
                }
                None => out.push(Move::quiet(from, to)),
            }
            nf += df;
            nr += dr;
        }
    }
}

fn gen_pawn_moves(board: &Board, from: Square, side: Color, en_passant: Option<Square>, out: &mut Vec<Move>) {
    let f = file_of(from) as i8;
    let r = rank_of(from) as i8;
    let (dir, start_rank, promo_rank): (i8, i8, i8) = if side == Color::White {
        (1, 1, 7)
    } else {
        (-1, 6, 0)
    };

    let one_forward_r = r + dir;
    if square_in_bounds(f, one_forward_r) {
        let one_forward = square(f as u8, one_forward_r as u8);
        if board.piece_at(one_forward).is_none() {
            push_pawn_move(from, one_forward, one_forward_r, promo_rank, out);

            if r == start_rank {
                let two_forward_r = r + dir * 2;
                let two_forward = square(f as u8, two_forward_r as u8);
                if board.piece_at(two_forward).is_none() {
                    out.push(Move::quiet(from, two_forward));
                }
            }
        }
    }

    for df in [-1, 1] {
        let nf = f + df;
        let nr = r + dir;
        if !square_in_bounds(nf, nr) {
            continue;
        }
        let to = square(nf as u8, nr as u8);
        if let Some(target) = board.piece_at(to) {
            if target.color != side {
                push_pawn_move(from, to, nr, promo_rank, out);
            }
        } else if Some(to) == en_passant {
            out.push(Move {
                from,
                to,
                promotion: None,
                is_en_passant: true,
                is_castle_kingside: false,
                is_castle_queenside: false,
            });
        }
    }
}

fn push_pawn_move(from: Square, to: Square, to_rank: i8, promo_rank: i8, out: &mut Vec<Move>) {
    if to_rank == promo_rank {
        for kind in [PieceKind::Queen, PieceKind::Rook, PieceKind::Bishop, PieceKind::Knight] {
            out.push(Move {
                from,
                to,
                promotion: Some(kind),
                is_en_passant: false,
                is_castle_kingside: false,
                is_castle_queenside: false,
            });
        }
    } else {
        out.push(Move::quiet(from, to));
    }
}

fn gen_castle_moves(board: &Board, from: Square, side: Color, castling: &CastlingRights, out: &mut Vec<Move>) {
    let enemy = side.opposite();
    let (rank, kingside_right, queenside_right) = match side {
        Color::White => (0u8, castling.white_kingside, castling.white_queenside),
        Color::Black => (7u8, castling.black_kingside, castling.black_queenside),
    };
    let e = square(4, rank);
    if from != e || is_square_attacked(board, e, enemy) {
        return;
    }

    if kingside_right {
        let f = square(5, rank);
        let g = square(6, rank);
        let h = square(7, rank);
        if board.piece_at(f).is_none()
            && board.piece_at(g).is_none()
            && board.piece_at(h).map(|p| p.kind == PieceKind::Rook && p.color == side) == Some(true)
            && !is_square_attacked(board, f, enemy)
            && !is_square_attacked(board, g, enemy)
        {
            out.push(Move {
                from,
                to: g,
                promotion: None,
                is_en_passant: false,
                is_castle_kingside: true,
                is_castle_queenside: false,
            });
        }
    }

    if queenside_right {
        let d = square(3, rank);
        let c = square(2, rank);
        let b = square(1, rank);
        let a = square(0, rank);
        if board.piece_at(d).is_none()
            && board.piece_at(c).is_none()
            && board.piece_at(b).is_none()
            && board.piece_at(a).map(|p| p.kind == PieceKind::Rook && p.color == side) == Some(true)
            && !is_square_attacked(board, d, enemy)
            && !is_square_attacked(board, c, enemy)
        {
            out.push(Move {
                from,
                to: c,
                promotion: None,
                is_en_passant: false,
                is_castle_kingside: false,
                is_castle_queenside: true,
            });
        }
    }
}

/// Applies a move to a board copy, including special-move side effects
/// (en passant capture, castling rook hop, promotion). Does not validate
/// legality — callers are expected to only pass moves from `legal_moves`.
pub fn apply_move_to_board(board: &Board, mv: &Move) -> Board {
    let mut next = board.clone();
    let Some(mut moving) = next.piece_at(mv.from) else {
        return next;
    };
    next.set(mv.from, None);

    if mv.is_en_passant {
        let captured_rank = rank_of(mv.from);
        let captured_sq = square(file_of(mv.to), captured_rank);
        next.set(captured_sq, None);
    }

    if let Some(promo_kind) = mv.promotion {
        moving = Piece {
            kind: promo_kind,
            color: moving.color,
        };
    }

    next.set(mv.to, Some(moving));

    if mv.is_castle_kingside {
        let rank = rank_of(mv.from);
        let rook = next.piece_at(square(7, rank));
        next.set(square(7, rank), None);
        next.set(square(5, rank), rook);
    } else if mv.is_castle_queenside {
        let rank = rank_of(mv.from);
        let rook = next.piece_at(square(0, rank));
        next.set(square(0, rank), None);
        next.set(square(3, rank), rook);
    }

    next
}

/// Legal moves: pseudo-legal moves that do not leave the mover's own king
/// in check (including castling, which is additionally checked square by
/// square in `gen_castle_moves`).
pub fn legal_moves(
    board: &Board,
    side: Color,
    castling: &CastlingRights,
    en_passant: Option<Square>,
) -> Vec<Move> {
    pseudo_legal_moves(board, side, castling, en_passant)
        .into_iter()
        .filter(|mv| {
            let resulting_board = apply_move_to_board(board, mv);
            match resulting_board.find_king(side) {
                Some(king_sq) => !is_square_attacked(&resulting_board, king_sq, side.opposite()),
                None => false,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{parse_square, Piece};

    fn put(board: &mut Board, sq: &str, kind: PieceKind, color: Color) {
        board.set(parse_square(sq).unwrap(), Some(Piece { kind, color }));
    }

    #[test]
    fn en_passant_capture_is_generated_and_applied() {
        // White pawn on e5, black just double-pushed d7-d5: en passant target is d6.
        let mut board = Board::empty();
        put(&mut board, "e5", PieceKind::Pawn, Color::White);
        put(&mut board, "d5", PieceKind::Pawn, Color::Black);
        put(&mut board, "e1", PieceKind::King, Color::White);
        put(&mut board, "e8", PieceKind::King, Color::Black);

        let en_passant_target = parse_square("d6");
        let moves = legal_moves(&board, Color::White, &CastlingRights::all(), en_passant_target);

        let capture = moves
            .iter()
            .find(|m| m.from == parse_square("e5").unwrap() && m.to == parse_square("d6").unwrap())
            .expect("en passant capture should be a legal move");
        assert!(capture.is_en_passant);

        let result = apply_move_to_board(&board, capture);
        assert!(result.piece_at(parse_square("d5").unwrap()).is_none(), "captured pawn should be removed");
        assert!(result.piece_at(parse_square("d6").unwrap()).is_some(), "capturing pawn should land on d6");
    }

    #[test]
    fn castling_kingside_is_available_when_clear_and_safe() {
        let mut board = Board::empty();
        put(&mut board, "e1", PieceKind::King, Color::White);
        put(&mut board, "h1", PieceKind::Rook, Color::White);
        put(&mut board, "e8", PieceKind::King, Color::Black);

        let moves = legal_moves(&board, Color::White, &CastlingRights::all(), None);
        let castle = moves.iter().find(|m| m.is_castle_kingside);
        assert!(castle.is_some(), "castling kingside should be legal on a clear, safe back rank");

        let result = apply_move_to_board(&board, castle.unwrap());
        assert_eq!(result.piece_at(parse_square("g1").unwrap()).unwrap().kind, PieceKind::King);
        assert_eq!(result.piece_at(parse_square("f1").unwrap()).unwrap().kind, PieceKind::Rook);
    }

    #[test]
    fn castling_is_blocked_when_king_passes_through_check() {
        let mut board = Board::empty();
        put(&mut board, "e1", PieceKind::King, Color::White);
        put(&mut board, "h1", PieceKind::Rook, Color::White);
        put(&mut board, "e8", PieceKind::King, Color::Black);
        // Black rook on f8 attacks f1, the square the king must cross.
        put(&mut board, "f8", PieceKind::Rook, Color::Black);

        let moves = legal_moves(&board, Color::White, &CastlingRights::all(), None);
        assert!(!moves.iter().any(|m| m.is_castle_kingside), "cannot castle through an attacked square");
    }

    #[test]
    fn pawn_reaching_last_rank_generates_all_four_promotions() {
        let mut board = Board::empty();
        put(&mut board, "e7", PieceKind::Pawn, Color::White);
        put(&mut board, "e1", PieceKind::King, Color::White);
        put(&mut board, "e8", PieceKind::King, Color::Black);
        // Move the black king so e8 is free... actually keep it simple: pawn promotes on e8
        // only if e8 is empty, so place black king elsewhere.
        board.set(parse_square("e8").unwrap(), None);
        put(&mut board, "a8", PieceKind::King, Color::Black);

        let moves = legal_moves(&board, Color::White, &CastlingRights::all(), None);
        let promotions: Vec<_> = moves
            .iter()
            .filter(|m| m.from == parse_square("e7").unwrap() && m.to == parse_square("e8").unwrap())
            .filter_map(|m| m.promotion)
            .collect();

        for kind in [PieceKind::Queen, PieceKind::Rook, PieceKind::Bishop, PieceKind::Knight] {
            assert!(promotions.contains(&kind), "missing promotion option {kind:?}");
        }
    }
}
