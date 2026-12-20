use std::{fmt::Display, str::FromStr};

use crate::error::{Error, Result};
use crate::types::{
    Color,
    Color::{Black, White},
    Kind, Piece, Square,
};

#[derive(Debug, Clone, Copy)]
pub struct Position {
    board: [Option<Piece>; 64],
    to_move: Color,
    castling_rights: CastlingRights,
    ep_target: Option<Square>,
    halfmove_clock: u8,
}

#[allow(clippy::struct_excessive_bools)] // Isn't a state machine
#[derive(Debug, Default, Clone, Copy)]
struct CastlingRights {
    w_kingside: bool,
    w_queenside: bool,
    b_kingside: bool,
    b_queenside: bool,
}

impl Position {
    #[must_use]
    pub fn start_pos() -> Self {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
            .expect("startpos FEN must be valid")
    }

    pub fn from_fen(fen_string: &str) -> Result<Self> {
        let fields: Vec<&str> = fen_string.split(' ').collect();
        if fields.len() != 6 {
            return Err(Error::Fen(format!(
                "expected 6 fields, got {}",
                fields.len()
            )));
        }
        let board = parse_fen_pieces(fields[0])?;
        let to_move = match fields[1] {
            "w" => White,
            "b" => Black,
            _ => return Err(Error::Fen("invalid side_to_move field".into())),
        };
        let mut castling_rights = CastlingRights::default();
        if fields[2].is_empty() {
            return Err(Error::Fen("invalid castling rights".into()));
        }
        if fields[2] != "-" {
            for r in fields[2].chars().collect::<Vec<char>>() {
                match r {
                    'K' => castling_rights.w_kingside = true,
                    'Q' => castling_rights.w_queenside = true,
                    'k' => castling_rights.b_kingside = true,
                    'q' => castling_rights.b_queenside = true,
                    _ => return Err(Error::Fen("invalid castling rights".into())),
                }
            }
        }
        let ep_target = match fields[3] {
            "-" => None,
            t => Some(Square::from_str(t)?),
        };
        let halfmove_clock = fields[4]
            .parse::<u8>()
            .map_err(|_| Error::Fen("couldn't parse halfmove clock".into()))?;
        Ok(Self {
            board,
            to_move,
            castling_rights,
            ep_target,
            halfmove_clock,
        })
    }
}

fn parse_fen_pieces(s: &str) -> Result<[Option<Piece>; 64]> {
    let ranks: Vec<&str> = s.split('/').collect();
    if ranks.len() != 8 {
        return Err(Error::Fen(format!("expected 8 ranks, got {}", ranks.len())));
    }
    let mut board: [Option<Piece>; 64] = [None; 64];
    let mut i = 0;
    let mut kings_count = (0, 0);
    for r in ranks.iter().rev() {
        if r.len() > 1 && r.chars().all(|c| c.is_ascii_digit()) {
            return Err(Error::Fen("malformed rank".into()));
        }
        let mut rank_length = 0;
        for c in r.chars() {
            let mut completed = 1;
            match c {
                'K' => {
                    board[i] = {
                        kings_count.0 += 1;
                        Some(Piece::WK)
                    }
                }
                'k' => {
                    board[i] = {
                        kings_count.1 += 1;
                        Some(Piece::BK)
                    }
                }
                'Q' => board[i] = Some(Piece::WQ),
                'q' => board[i] = Some(Piece::BQ),
                'R' => board[i] = Some(Piece::WR),
                'r' => board[i] = Some(Piece::BR),
                'B' => board[i] = Some(Piece::WB),
                'b' => board[i] = Some(Piece::BB),
                'N' => board[i] = Some(Piece::WN),
                'n' => board[i] = Some(Piece::BN),
                'P' => board[i] = Some(Piece::WP),
                'p' => board[i] = Some(Piece::BP),
                _ => match c.to_digit(10) {
                    Some(n) if (1..=8).contains(&n) => {
                        completed = n as usize;
                        for j in 0..completed {
                            board[i + j] = None;
                        }
                    }
                    _ => return Err(Error::Fen(format!("invalid char {c}"))),
                },
            }
            rank_length += completed;
            if rank_length > 8 {
                return Err(Error::Fen("bad rank size".into()));
            }
            i += completed;
        }
        if rank_length != 8 {
            return Err(Error::Fen("bad rank size".into()));
        }
    }
    if kings_count != (1, 1) {
        return Err(Error::Fen("too many kings, not enough thrones".into()));
    }
    Ok(board)
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Could have been simpler with a nested loop but oh well
        for i in 0..64 {
            // Row index
            if i % 8 == 0 {
                write!(f, " {} ", 8 - i / 8)?;
            }
            let c = if (i - (i / 8) % 2) % 2 == 0 { "135" } else { "95" };
            write!(f, "\x1b[48;2;{c};{c};{c}m \x1b[1m")?;
            // Transforming index so we print row 8 first
            if let Some(p) = self.board[8 * (7 - i / 8) + i % 8] {
                let ansi_piece_color = if p.color() == White { "\x1b[37m" } else { "\x1b[30m" };
                write!(f, "{ansi_piece_color}")?;
                match p.kind() {
                    Kind::King => write!(f, "K ")?,
                    Kind::Queen => write!(f, "Q ")?,
                    Kind::Rook => write!(f, "R ")?,
                    Kind::Bishop => write!(f, "B ")?,
                    Kind::Knight => write!(f, "N ")?,
                    Kind::Pawn => write!(f, "p ")?,
                }
            } else {
                write!(f, "  ")?;
            }
            if i % 8 == 7 {
                writeln!(f, "\x1b[0m ")?;
            }
        }
        writeln!(f, "    a  b  c  d  e  f  g  h")?;
        Ok(())
    }
}

// ==========
// Unit tests
// ==========

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_fen_accepts_valid() {
        for fen in [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2",
            "4k3/8/8/8/8/8/8/4K2R w K - 0 1",
            "r3k3/8/8/8/8/8/8/4K3 b q - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/8/4K3 b - - 100 300",
        ] {
            assert!(Position::from_fen(fen).is_ok(), "should accept '{fen}'");
        }
    }

    #[test]
    fn from_fen_rejects_invalid() {
        for fen in [
            // field count
            "",
            "4k3/8/8/8/8/8/8/4K3 w - - 0",
            "4k3/8/8/8/8/8/8/4K3 w - - 0 1 x",
            // side to move
            "4k3/8/8/8/8/8/8/4K3 W - - 0 1",
            "4k3/8/8/8/8/8/8/4K3 x - - 0 1",
            "4k3/8/8/8/8/8/8/4K3  - - 0 1",
            // castling
            "4k3/8/8/8/8/8/8/4K3 w -K - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w K- - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w X - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w  - 0 1",
            // ep target
            "4k3/8/8/8/8/8/8/4K3 w - e9 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - i3 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - e33 0 1",
            // board
            "4k3/3k4/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/2KK4/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/PPPPPPPPP/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/7/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/88/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/PPPPPPPPPPPPPPPP/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/0/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/9/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/x7/4K3 w - - 0 1",
            "4k3/8/8/8/8/8//4K3 w - - 0 1",
            "4k3/8/8/8/8/8/44/4K3 w - - 0 1",
            // counters
            "4k3/8/8/8/8/8/8/4K3 w - - -1 1",
            "4k3/8/8/8/8/8/8/4K3 w - - x 1",
        ] {
            assert!(Position::from_fen(fen).is_err(), "should reject '{fen}'");
        }
    }
}
