use crate::parser::ParseExtra;
use crate::parser::chumsky_ext::ParserExt;
use crate::parser::lexer::Token;
use chumsky::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Integer(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StitchKind {
    Skip,
    Chain,
    SlipStitch,
    SingleCrochet,
    HalfDoubleCrochet,
    DoubleCrochet,
    TrebleCrochet,
    DoubleTrebleCrochet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncVariant {
    Inc,
    Increase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecVariant {
    Dec,
    Decrease,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TogVariant {
    Tog,
    Together,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Over;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntoVariant {
    In,
    Into,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Next;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct A;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StitchVariant {
    St,
    Stitch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StitchesVariant {
    Sts,
    Stitches,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Magic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ring;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Circle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hyphen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Star;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftParen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RightParen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comma;

pub fn terminal<'src, I, T>(
    token: Token,
    value: T,
) -> impl Parser<'src, I, Spanned<T>, ParseExtra<'src, I::Token>> + Copy
where
    I: Input<'src, Token = Token, Span = SimpleSpan>,
    T: Copy,
{
    just(token)
        .to(value)
        .to_spanned()
        .labelled_with(move || token.to_string())
        .as_terminal()
}

pub fn int<'src, I>() -> impl Parser<'src, I, Spanned<Integer>, ParseExtra<'src, I::Token>> + Copy
where
    I: Input<'src, Token = Token, Span = SimpleSpan>,
{
    select! {
        Token::Integer(int) => Integer(int),
    }
    .labelled("integer")
    .as_terminal()
    .to_spanned()
}
