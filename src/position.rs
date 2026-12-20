use std::{fmt::Display, str::FromStr};

use conditional::conditional;

use crate::error::{Error, Result};
#[allow(clippy::enum_glob_use, clippy::wildcard_imports)] // No possible namespace conflict
use crate::types::{Color::*, Kind::*, *};

#[derive(Debug, Clone, Copy)]
pub struct Position {
    board: [Option<Piece>; 64],
    to_move: Color,
    castling_rights: CastlingRights,
    ep_target: Option<Square>,
    halfmove_clock: u8,
    fullmove_counter: u16,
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
        let rights: Vec<char> = fields[2].chars().collect();
        if rights.len() > 1 && rights[0] != '-' {
            for r in rights {
                match r {
                    'K' => castling_rights.w_kingside = true,
                    'Q' => castling_rights.w_queenside = true,
                    'k' => castling_rights.b_kingside = true,
                    'q' => castling_rights.b_queenside = true,
                    _ => return Err(Error::Fen("invalid castling rights".into())),
                }
            }
        } else if rights[0] != '-' {
            return Err(Error::Fen("invalid castling rights".into()));
        }
        let ep_target = match fields[3] {
            "-" => None,
            t => Some(Square::from_str(t)?),
        };
        let Some(halfmove_clock) = fields[4].parse::<u8>().ok() else {
            return Err(Error::Fen("couldn't parse halfmove clock".into()));
        };
        let Some(fullmove_counter) = fields[5].parse::<u16>().ok() else {
            return Err(Error::Fen("couldn't parse halfmove clock".into()));
        };
        Ok(Self {
            board,
            to_move,
            castling_rights,
            ep_target,
            halfmove_clock,
            fullmove_counter,
        })
    }

    #[allow(clippy::missing_panics_doc)] // Won't panic unless Self::from_fen is broken
    #[must_use]
    pub fn start_pos() -> Self {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap()
    }
}

fn parse_fen_pieces(s: &str) -> Result<[Option<Piece>; 64]> {
    let ranks: Vec<&str> = s.split('/').collect();
    if ranks.len() != 8 {
        return Err(Error::Fen(format!(
            "expected 8 ranks in pieces field, got {}",
            ranks.len()
        )));
    }
    let mut board: [Option<Piece>; 64] = [None; 64];
    let mut i = 0;
    for r in ranks.iter().rev() {
        for c in r.chars() {
            let mut increment = 1;
            match c {
                'K' => board[i] = Some(Piece { kind: King, color: White }),
                'k' => board[i] = Some(Piece { kind: King, color: Black }),
                'Q' => board[i] = Some(Piece { kind: Queen, color: White }),
                'q' => board[i] = Some(Piece { kind: Queen, color: Black }),
                'R' => board[i] = Some(Piece { kind: Rook, color: White }),
                'r' => board[i] = Some(Piece { kind: Rook, color: Black }),
                'B' => board[i] = Some(Piece { kind: Bishop, color: White }),
                'b' => board[i] = Some(Piece { kind: Bishop, color: Black }),
                'N' => board[i] = Some(Piece { kind: Knight, color: White }),
                'n' => board[i] = Some(Piece { kind: Knight, color: Black }),
                'P' => board[i] = Some(Piece { kind: Pawn, color: White }),
                'p' => board[i] = Some(Piece { kind: Pawn, color: Black }),
                _ => match c.to_digit(10) {
                    Some(n) if n <= 8 => {
                        increment = n as usize;
                        for j in 0..increment {
                            board[i + j] = None;
                        }
                    }
                    _ => return Err(Error::Fen(format!("invalid char {c} in pieces field"))),
                },
            }
            i += increment;
        }
        if i % 8 != 0 {
            return Err(Error::Fen("bad rank size in pieces field".into()));
        }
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
            let c = conditional!((i-(i/8)%2)%2 == 0 ? "135" : "95");
            write!(f, "\x1b[48;2;{c};{c};{c}m \x1b[1m")?;
            // Transforming index so we print row 8 first
            if let Some(Piece { kind: k, color: c }) = self.board[8 * (7 - i / 8) + i % 8] {
                let ansi_piece_color = conditional!(c == White ? "\x1b[37m" : "\x1b[30m");
                write!(f, "{ansi_piece_color}")?;
                match k {
                    King => write!(f, "K ")?,
                    Queen => write!(f, "Q ")?,
                    Rook => write!(f, "R ")?,
                    Bishop => write!(f, "B ")?,
                    Knight => write!(f, "N ")?,
                    Pawn => write!(f, "p ")?,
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
