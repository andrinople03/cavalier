#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("type error: {0}")]
    Type(String),
    #[error("FEN error: {0}")]
    Fen(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
