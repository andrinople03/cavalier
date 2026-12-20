use std::str::FromStr;

use tracing::instrument;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Square(u8);

impl Square {
    pub fn new(n: u8) -> Result<Self> {
        if n < 64 {
            Ok(Self(n))
        } else {
            Err(Error::Type(format!("invalid square ({n})")))
        }
    }

    /// Create square from file and rank numbers (1..=8)
    pub fn from_file_rank(file: u8, rank: u8) -> Result<Self> {
        if (1..=8).contains(&file) && (1..=8).contains(&rank) {
            Ok(Self((rank - 1) * 8 + (file - 1)))
        } else {
            Err(Error::Type(format!("invalid square ({file}, {rank})")))
        }
    }

    #[must_use]
    pub fn get(&self) -> u8 {
        self.0
    }
}

impl FromStr for Square {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars = s.chars().collect::<Vec<char>>();
        let [f, r] = chars.as_slice() else {
            return Err(Error::Type(format!("invalid square ({s})")));
        };
        let file = match f {
            'a'..='h' => Some((*f as u8) - b'a' + 1),
            _ => None,
        };
        let rank = r.to_digit(10);
        match (file, rank) {
            #[allow(clippy::cast_possible_truncation)]
            (Some(f), Some(r)) if (1..=8).contains(&r) => Self::from_file_rank(f, r as u8),
            _ => Err(Error::Type(format!("invalid coords ({s})"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    WK,
    WQ,
    WR,
    WB,
    WN,
    WP,
    BK,
    BQ,
    BR,
    BB,
    BN,
    BP,
}

impl Piece {
    #[must_use]
    pub fn kind(&self) -> Kind {
        match self {
            Piece::WK | Piece::BK => Kind::King,
            Piece::WQ | Piece::BQ => Kind::Queen,
            Piece::WR | Piece::BR => Kind::Rook,
            Piece::WB | Piece::BB => Kind::Bishop,
            Piece::WN | Piece::BN => Kind::Knight,
            Piece::WP | Piece::BP => Kind::Pawn,
        }
    }

    #[must_use]
    pub fn color(&self) -> Color {
        match self {
            Piece::WK | Piece::WQ | Piece::WR | Piece::WB | Piece::WN | Piece::WP => Color::White,
            Piece::BK | Piece::BQ | Piece::BR | Piece::BB | Piece::BN | Piece::BP => Color::Black,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Black,
    White,
}

// ==========
// Unit tests
// ==========

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_str_valid_squares() {
        for (s, expected) in [
            ("a1", 0),
            ("h1", 7),
            ("a8", 56),
            ("h8", 63),
            ("e4", 28),
            ("d5", 35),
        ] {
            assert_eq!(
                Square::from_str(s).unwrap().get(),
                expected,
                "bad square {s}"
            );
        }
    }

    #[test]
    fn from_str_invalid() {
        for s in ["i1", "a0", "a9", "aa", "1a", "", "a11", "A1", "e4 "] {
            assert!(Square::from_str(s).is_err(), "{s:?} should be rejected");
        }
    }

    #[test]
    fn from_str_case_sensitive() {
        // À ajuster selon ton choix : si tu acceptes "E4", inverse les deux.
        assert!(Square::from_str("e4").is_ok());
        assert!(Square::from_str("E4").is_err());
    }
}
