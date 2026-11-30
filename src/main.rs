use std::io::{self, Write};

use chess_rs::board::{parse_square, Color, PieceKind};
use chess_rs::game::{GameState, Outcome};
use chess_rs::moves::Move;

fn main() {
    let mut state = GameState::new();

    loop {
        println!("{}", state.board);
        println!("Vez das {}", color_label(state.side_to_move));
        if state.is_in_check() {
            println!("Xeque!");
        }

        match state.outcome() {
            Outcome::Checkmate(winner) => {
                println!("Xeque-mate! Vencedor: {}", color_label(winner));
                break;
            }
            Outcome::Stalemate => {
                println!("Empate por afogamento (stalemate).");
                break;
            }
            Outcome::DrawFiftyMoveRule => {
                println!("Empate pela regra dos 50 lances.");
                break;
            }
            Outcome::InProgress => {}
        }

        let legal = state.legal_moves();
        let input = match read_move_input() {
            Some(s) => s,
            None => {
                println!("Saindo.");
                break;
            }
        };

        match parse_move_input(&input, &legal) {
            Some(mv) => {
                state.make_move(&mv);
            }
            None => {
                println!("Jogada inválida: \"{input}\". Use o formato de2d4 (origem+destino), com sufixo q/r/b/n para promoção.");
            }
        }
    }
}

fn color_label(color: Color) -> &'static str {
    match color {
        Color::White => "Brancas",
        Color::Black => "Pretas",
    }
}

fn read_move_input() -> Option<String> {
    print!("Jogada (ex: e2e4, ou \"sair\"): ");
    io::stdout().flush().ok()?;
    let mut line = String::new();
    let bytes_read = io::stdin().read_line(&mut line).ok()?;
    if bytes_read == 0 {
        return None;
    }
    let trimmed = line.trim();
    if trimmed.eq_ignore_ascii_case("sair") || trimmed.eq_ignore_ascii_case("quit") {
        return None;
    }
    Some(trimmed.to_string())
}

/// Parses input like "e2e4" or "e7e8q" and matches it against the list of
/// currently legal moves, so illegal or malformed input is always rejected.
fn parse_move_input(input: &str, legal: &[Move]) -> Option<Move> {
    if input.len() < 4 {
        return None;
    }
    let from = parse_square(&input[0..2])?;
    let to = parse_square(&input[2..4])?;
    let promotion = match input.get(4..5) {
        Some("q") => Some(PieceKind::Queen),
        Some("r") => Some(PieceKind::Rook),
        Some("b") => Some(PieceKind::Bishop),
        Some("n") => Some(PieceKind::Knight),
        Some(_) => return None,
        None => None,
    };

    legal
        .iter()
        .find(|mv| mv.from == from && mv.to == to && mv.promotion == promotion)
        .copied()
}

