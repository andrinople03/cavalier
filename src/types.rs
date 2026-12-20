use std::str::FromStr;

use crate::error::{Error, Result};

#[derive(Debug)]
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
    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        todo!("square from str");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub color: Color,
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
