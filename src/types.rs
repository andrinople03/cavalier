use std::str::FromStr;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Square((u8, u8));

impl Square {
    pub fn new(file: u8, rank: u8) -> Result<Self> {
        if (0..7).contains(&file) && (0..7).contains(&rank) {
            Ok(Self((file, rank)))
        } else {
            Err(Error::Type(format!("invalid square ({file}, {rank}")))
        }
    }
}

impl FromStr for Square {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!("square from str");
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
