use std::ops::Range;

mod ast;
mod code_mirror;
mod cst;
mod lexer;
mod tokens;

type Span = Range<usize>;
