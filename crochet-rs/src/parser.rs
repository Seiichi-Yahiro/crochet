use chumsky::error::Rich;
use chumsky::extra;
use chumsky::prelude::SimpleSpan;
use std::fmt::Display;

mod ast;
mod chumsky_ext;
mod code_mirror;
mod cst;
pub mod instruction;
mod lexer;
mod terminal;
mod utils;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Unknown,
}

impl Display for ParseError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(fmt, "{:?}", self)
    }
}

pub type ParseExtra<'src, I> = extra::Err<Rich<'src, I, SimpleSpan, ParseError>>;
