use std::fmt;

use crate::sgf::ParseError;

#[derive(Debug)]
pub enum GoError {
    Io(std::io::Error),
    Parse(ParseError),
    IllegalMove(String),
    SgfFmt(String),
    Other(String),
}

impl fmt::Display for GoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GoError::Io(e) => write!(f, "io error: {}", e),
            GoError::Parse(e) => write!(f, "parse error: {}", e),
            GoError::IllegalMove(s) => write!(f, "illegal move: {}", s),
            GoError::SgfFmt(s) => write!(f, "sgf error: {}", s),
            GoError::Other(s) => write!(f, "error: {}", s),
        }
    }
}

impl std::error::Error for GoError {}

impl From<std::io::Error> for GoError {
    fn from(e: std::io::Error) -> Self {
        GoError::Io(e)
    }
}

impl From<ParseError> for GoError {
    fn from(e: ParseError) -> Self {
        GoError::Parse(e)
    }
}

impl From<std::fmt::Error> for GoError {
    fn from(_e: std::fmt::Error) -> Self {
        GoError::SgfFmt("format error".to_string())
    }
}

impl From<crate::board::IllegalMoveError> for GoError {
    fn from(e: crate::board::IllegalMoveError) -> Self {
        GoError::IllegalMove(format!("{:?}", e))
    }
}

impl From<crate::TreeError> for GoError {
    fn from(e: crate::TreeError) -> Self {
        GoError::SgfFmt(format!("tree error: {}", e))
    }
}
