//! Perft (performance test) counts the number of leaf nodes reachable at a
//! given depth from the starting position. It's the standard way to verify
//! a chess move generator: well-known positions have well-known perft
//! values, and any rule bug (castling, en passant, promotion, pins) shows
//! up as a wrong count.

use chess_rs::board::Board;
use chess_rs::game::GameState;
use chess_rs::moves::{legal_moves, CastlingRights};

fn perft(board: &Board, side: chess_rs::board::Color, castling: &CastlingRights, en_passant: Option<u8>, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let moves = legal_moves(board, side, castling, en_passant);
    if depth == 1 {
        return moves.len() as u64;
    }

    let mut nodes = 0;
    for mv in moves {
        let mut state = GameState {
            board: board.clone(),
            side_to_move: side,
            castling: *castling,
            en_passant,
            halfmove_clock: 0,
            fullmove_number: 1,
        };
        state.make_move(&mv);
        nodes += perft(&state.board, state.side_to_move, &state.castling, state.en_passant, depth - 1);
    }
    nodes
}

#[test]
fn perft_depth_1_from_start_is_20() {
    let state = GameState::new();
    assert_eq!(perft(&state.board, state.side_to_move, &state.castling, state.en_passant, 1), 20);
}

#[test]
fn perft_depth_2_from_start_is_400() {
    let state = GameState::new();
    assert_eq!(perft(&state.board, state.side_to_move, &state.castling, state.en_passant, 2), 400);
}

#[test]
fn perft_depth_3_from_start_is_8902() {
    let state = GameState::new();
    assert_eq!(perft(&state.board, state.side_to_move, &state.castling, state.en_passant, 3), 8902);
}

#[test]
fn perft_depth_4_from_start_is_197281() {
    let state = GameState::new();
    assert_eq!(perft(&state.board, state.side_to_move, &state.castling, state.en_passant, 4), 197_281);
}
