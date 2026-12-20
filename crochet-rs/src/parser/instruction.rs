#[cfg(test)]
mod tests;

use crate::parser::chumsky_ext::ParserExt;
use crate::parser::lexer::Token;
use crate::utils::Either;
use chumsky::prelude::*;
use std::fmt::Display;
use std::num::IntErrorKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    IntegerOverflow,
    Unknown,
}

impl Display for ParseError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(fmt, "{:?}", self)
    }
}

pub type Extra<'src, I> = extra::Err<Rich<'src, I, SimpleSpan, ParseError>>;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MagicRingVariant {
    Mr(Spanned<Mr>),
    Mc(Spanned<Mc>),
    MagicRing {
        magic: Spanned<Magic>,
        ring: Spanned<Ring>,
    },
    MagicCircle {
        magic: Spanned<Magic>,
        circle: Spanned<Circle>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StitchSuffix {
    Tog {
        amount: Spanned<Integer>,
        tog: Spanned<TogVariant>,
    },
    Inc {
        hyphen: Spanned<Hyphen>,
        inc: Spanned<IncVariant>,
    },
    Dec {
        hyphen: Spanned<Hyphen>,
        dec: Spanned<DecVariant>,
        over: Option<DecOverSuffix>,
    },
    Into(IntoSuffix),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecOverSuffix {
    pub over: Spanned<Over>,
    pub next: Option<Spanned<Next>>,
    pub amount: Spanned<Integer>,
    pub stitches: Spanned<StitchesVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatMaybeStar {
    pub amount: Spanned<Integer>,
    pub star: Option<Spanned<Star>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatWithStar {
    pub amount: Spanned<Integer>,
    pub star: Spanned<Star>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListItem<I, S> {
    Item(I),
    Separator(S),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatedStitch {
    repeat: Option<RepeatMaybeStar>,
    stitch: Spanned<StitchKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParenthesisPair {
    left_paren: Spanned<LeftParen>,
    right_paren: Spanned<RightParen>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group<T> {
    content: T,
    parenthesis_pair: ParenthesisPair,
}

pub type List<T> = Group<Vec<ListItem<T, Spanned<Comma>>>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntoSuffix {
    MagicRing {
        into: Spanned<IntoVariant>,
        a: Option<Spanned<A>>,
        magic_ring: MagicRingVariant,
    },
    Stitch {
        into: Spanned<IntoVariant>,
        next: Spanned<Next>,
        stitch: Spanned<StitchVariant>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Stitch {
        repeat: Option<RepeatMaybeStar>,
        stitch: Spanned<StitchKind>,
        suffix: Option<StitchSuffix>,
    },
    Inc {
        repeat: Option<RepeatMaybeStar>,
        inc: Spanned<IncVariant>,
    },
    Dec {
        repeat: Option<RepeatMaybeStar>,
        dec: Spanned<DecVariant>,
        over: Option<DecOverSuffix>,
    },
    ListInto {
        repeat: Option<RepeatWithStar>,
        list: List<RepeatedStitch>,
        into: IntoSuffix,
    },
    List {
        repeat: Option<RepeatWithStar>,
        list: List<Instruction>,
    },
}

fn terminal<'src, I, T>(
    token: Token<'src>,
    value: T,
) -> impl Parser<'src, I, Spanned<T>, Extra<'src, I::Token>> + Copy
where
    I: Input<'src, Token = Token<'src>, Span = SimpleSpan>,
    T: Copy,
{
    just(token)
        .to(value)
        .to_spanned()
        .labelled_with(move || token.to_string())
        .as_terminal()
}

fn int<'src, I>() -> impl Parser<'src, I, Spanned<Integer>, Extra<'src, I::Token>> + Copy
where
    I: Input<'src, Token = Token<'src>, Span = SimpleSpan>,
{
    select! {
        Token::Integer(s) => s,
    }
    .labelled("integer")
    .as_terminal()
    .validate(|value, extra, emitter| match value.parse::<u32>() {
        Ok(int) => Integer(int),
        Err(error) => {
            let parse_error = match error.kind() {
                IntErrorKind::PosOverflow => ParseError::IntegerOverflow,
                _ => ParseError::Unknown,
            };

            emitter.emit(Rich::custom(extra.span(), parse_error));

            Integer(0)
        }
    })
    .to_spanned()
}

fn non_empty_vec_of<'src, I, Item, Separator>(
    item_p: impl Parser<'src, I, Item, Extra<'src, I::Token>> + Clone,
    separator_p: impl Parser<'src, I, Separator, Extra<'src, I::Token>> + Clone,
) -> impl Parser<'src, I, Vec<ListItem<Item, Separator>>, Extra<'src, I::Token>> + Clone
where
    I: Input<'src, Token = Token<'src>, Span = SimpleSpan>,
{
    let item = item_p.map(ListItem::Item);
    let separator = separator_p.map(ListItem::Separator);

    item.clone()
        .then(separator.then(item).repeated().collect::<Vec<_>>().or_not())
        .map(|(head, tail)| {
            let tail_iter = tail.into_iter().flatten().flat_map(|(sep, it)| [sep, it]);
            std::iter::once(head).chain(tail_iter).collect::<Vec<_>>()
        })
}

pub fn instruction_parser<'src, I>() -> impl Parser<'src, I, Instruction, Extra<'src, I::Token>>
where
    I: Input<'src, Token = Token<'src>, Span = SimpleSpan>,
{
    let stitch_without_insertion = choice((
        terminal(Token::Sk, StitchKind::Skip),
        terminal(Token::Ch, StitchKind::Chain),
    ))
    .boxed();

    let stitch_with_insertion = choice((
        terminal(Token::SlSt, StitchKind::SlipStitch),
        terminal(Token::Sl, StitchKind::SlipStitch),
        terminal(Token::Ss, StitchKind::SlipStitch),
        terminal(Token::Sc, StitchKind::SingleCrochet),
        terminal(Token::Hdc, StitchKind::HalfDoubleCrochet),
        terminal(Token::Dc, StitchKind::DoubleCrochet),
        terminal(Token::Tr, StitchKind::TrebleCrochet),
        terminal(Token::Dtr, StitchKind::DoubleTrebleCrochet),
    ))
    .boxed();

    let hyphen = terminal(Token::Hyphen, Hyphen);
    let left_paren = terminal(Token::LeftParen, LeftParen);
    let right_paren = terminal(Token::RightParen, RightParen);
    let comma = terminal(Token::Comma, Comma);
    let over = terminal(Token::Over, Over);
    let next = terminal(Token::Next, Next);
    let a = terminal(Token::A, A);
    let mr = terminal(Token::Mr, Mr);
    let mc = terminal(Token::Mc, Mc);
    let magic = terminal(Token::Magic, Magic);
    let ring = terminal(Token::Ring, Ring);
    let circle = terminal(Token::Circle, Circle);
    let star = terminal(Token::Star, Star);

    let repeat_with_star = int()
        .then(star)
        .map(|(amount, star)| RepeatWithStar { amount, star })
        .boxed();

    let repeat_maybe_star = int()
        .then(star.or_not())
        .map(|(amount, maybe_star)| RepeatMaybeStar {
            amount,
            star: maybe_star,
        })
        .boxed();

    let tog_variant = choice((
        terminal(Token::Tog, TogVariant::Tog),
        terminal(Token::Together, TogVariant::Together),
    ));

    let inc_variant = choice((
        terminal(Token::Inc, IncVariant::Inc),
        terminal(Token::Increase, IncVariant::Increase),
    ));

    let dec_variant = choice((
        terminal(Token::Dec, DecVariant::Dec),
        terminal(Token::Decrease, DecVariant::Decrease),
    ));

    let into_variant = choice((
        terminal(Token::In, IntoVariant::In),
        terminal(Token::Into, IntoVariant::Into),
    ));

    let stitch_variant = choice((
        terminal(Token::St, StitchVariant::St),
        terminal(Token::Stitch, StitchVariant::Stitch),
    ));

    let stitches_variant = choice((
        terminal(Token::Sts, StitchesVariant::Sts),
        terminal(Token::Stitches, StitchesVariant::Stitches),
    ));

    let dec_over_suffix = over
        .then(next.or_not())
        .then(int())
        .then(stitches_variant)
        .map(|(((over, next), amount), stitches)| DecOverSuffix {
            over,
            next,
            amount,
            stitches,
        })
        .boxed();

    let magic_ring = choice((
        mr.map(MagicRingVariant::Mr),
        mc.map(MagicRingVariant::Mc),
        magic
            .then(ring)
            .map(|(magic, ring)| MagicRingVariant::MagicRing { magic, ring }),
        magic
            .then(circle)
            .map(|(magic, circle)| MagicRingVariant::MagicCircle { magic, circle }),
    ))
    .boxed();

    let into_suffix = {
        let next_stitch_suffix = next.then(stitch_variant).map(Either::Left);
        let magic_ring_suffix = a.or_not().then(magic_ring).map(Either::Right);

        into_variant
            .then(choice((next_stitch_suffix, magic_ring_suffix)))
            .map(|(into, stitch_or_magic_ring)| match stitch_or_magic_ring {
                Either::Left((next, stitch)) => IntoSuffix::Stitch { into, next, stitch },
                Either::Right((a, magic_ring)) => IntoSuffix::MagicRing {
                    into,
                    a,
                    magic_ring,
                },
            })
            .boxed()
    };

    let stitch_entry = {
        let without_insertion = stitch_without_insertion.map(|stitch| Instruction::Stitch {
            repeat: None,
            stitch,
            suffix: None,
        });

        let with_insertion = stitch_with_insertion
            .clone()
            .then(
                choice((
                    int()
                        .then(tog_variant)
                        .map(|(amount, tog)| StitchSuffix::Tog { amount, tog }),
                    hyphen
                        .then(choice((
                            inc_variant.map(Either::Left),
                            dec_variant
                                .then(dec_over_suffix.clone().or_not())
                                .map(Either::Right),
                        )))
                        .map(|(hyphen, inc_or_dec)| match inc_or_dec {
                            Either::Left(inc) => StitchSuffix::Inc { hyphen, inc },
                            Either::Right((dec, over)) => StitchSuffix::Dec { hyphen, dec, over },
                        }),
                    into_suffix.clone().map(StitchSuffix::Into),
                ))
                .or_not(),
            )
            .map(|(stitch, suffix)| Instruction::Stitch {
                repeat: None,
                stitch,
                suffix,
            });

        choice((without_insertion, with_insertion)).boxed()
    };

    let inc_entry = inc_variant
        .map(|inc| Instruction::Inc { repeat: None, inc })
        .boxed();

    let dec_entry = dec_variant
        .then(dec_over_suffix.or_not())
        .map(|(dec, over)| Instruction::Dec {
            repeat: None,
            dec,
            over,
        })
        .boxed();

    let repeated_stitch_with_insertion = repeat_maybe_star
        .clone()
        .or_not()
        .then(stitch_with_insertion)
        .map(|(repeat, stitch)| RepeatedStitch { repeat, stitch })
        .boxed();

    recursive(|instruction| {
        choice((
            repeat_with_star
                .or_not()
                .then(left_paren)
                .then(choice((
                    non_empty_vec_of(repeated_stitch_with_insertion, comma)
                        .then(right_paren)
                        .then(into_suffix)
                        .map(Either::Left),
                    non_empty_vec_of(instruction, comma)
                        .then(right_paren)
                        .map(Either::Right),
                )))
                .map(|((repeat, left_paren), either)| match either {
                    Either::Left(((list, right_paren), into)) => Instruction::ListInto {
                        repeat,
                        list: List {
                            content: list,
                            parenthesis_pair: ParenthesisPair {
                                left_paren,
                                right_paren,
                            },
                        },
                        into,
                    },
                    Either::Right((list, right_paren)) => Instruction::List {
                        repeat,
                        list: List {
                            content: list,
                            parenthesis_pair: ParenthesisPair {
                                left_paren,
                                right_paren,
                            },
                        },
                    },
                }),
            repeat_maybe_star
                .or_not()
                .then(choice((stitch_entry, inc_entry, dec_entry)))
                .map(|(repeat, instruction)| match instruction {
                    Instruction::Stitch { stitch, suffix, .. } => Instruction::Stitch {
                        repeat,
                        stitch,
                        suffix,
                    },
                    Instruction::Inc { inc, .. } => Instruction::Inc { repeat, inc },
                    Instruction::Dec { dec, over, .. } => Instruction::Dec { repeat, dec, over },
                    _ => {
                        unreachable!();
                    }
                }),
        ))
    })
}
