#[cfg(test)]
mod tests;

use crate::parser::chumsky_ext::ParserExt;
use crate::parser::lexer::Token;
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
    },
    DecOver {
        hyphen: Spanned<Hyphen>,
        dec: Spanned<DecVariant>,
        over: DecOverSuffix,
    },
    IntoNextStitch(IntoNextStitchSuffix),
    IntoMagicRing {
        into: Spanned<IntoVariant>,
        a: Option<Spanned<A>>,
        magic_ring: MagicRingVariant,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntoNextStitchSuffix {
    pub into: Spanned<IntoVariant>,
    pub next: Spanned<Next>,
    pub stitch: Spanned<StitchVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecOverSuffix {
    pub over: Spanned<Over>,
    pub next: Option<Spanned<Next>>,
    pub amount: Spanned<Integer>,
    pub stitches: Spanned<StitchesVariant>,
}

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
pub enum Instruction {
    Stitch {
        repeat: Option<Repeat>,
        stitch: Spanned<StitchKind>,
        suffix: Option<StitchSuffix>,
    },
    Inc {
        repeat: Option<Repeat>,
        inc: Spanned<IncVariant>,
    },
    Dec {
        repeat: Option<Repeat>,
        dec: Spanned<DecVariant>,
        over: Option<DecOverSuffix>,
    },
    GroupInto {
        left_paren: Spanned<LeftParen>,
        group: Vec<ListItem<Instruction, Spanned<Comma>>>,
        right_paren: Spanned<RightParen>,
        into: IntoNextStitchSuffix,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repeat {
    pub amount: Spanned<Integer>,
    pub star: Option<Spanned<Star>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListItem<I, S> {
    Item(I),
    Separator(S),
}

pub fn instruction_parser<'src, I>() -> impl Parser<'src, I, Instruction, Extra<'src, I::Token>>
where
    I: Input<'src, Token = Token<'src>, Span = SimpleSpan>,
{
    let int = || {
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
        .boxed()
    };

    let stitch_without_insertion = || {
        choice((
            just(Token::Sk)
                .to(StitchKind::Skip)
                .labelled_with(|| Token::Sk.to_string())
                .as_terminal(),
            just(Token::Ch)
                .to(StitchKind::Chain)
                .labelled_with(|| Token::Ch.to_string())
                .as_terminal(),
        ))
        .to_spanned()
        .boxed()
    };

    let stitch_with_insertion = || {
        choice((
            just(Token::SlSt)
                .to(StitchKind::SlipStitch)
                .labelled_with(|| Token::SlSt.to_string())
                .as_terminal(),
            just(Token::Sl)
                .to(StitchKind::SlipStitch)
                .labelled_with(|| Token::Sl.to_string())
                .as_terminal(),
            just(Token::Ss)
                .to(StitchKind::SlipStitch)
                .labelled_with(|| Token::Ss.to_string())
                .as_terminal(),
            just(Token::Sc)
                .to(StitchKind::SingleCrochet)
                .labelled_with(|| Token::Sc.to_string())
                .as_terminal(),
            just(Token::Hdc)
                .to(StitchKind::HalfDoubleCrochet)
                .labelled_with(|| Token::Hdc.to_string())
                .as_terminal(),
            just(Token::Dc)
                .to(StitchKind::DoubleCrochet)
                .labelled_with(|| Token::Dc.to_string())
                .as_terminal(),
            just(Token::Tr)
                .to(StitchKind::TrebleCrochet)
                .labelled_with(|| Token::Tr.to_string())
                .as_terminal(),
            just(Token::Dtr)
                .to(StitchKind::DoubleTrebleCrochet)
                .labelled_with(|| Token::Dtr.to_string())
                .as_terminal(),
        ))
        .to_spanned()
        .boxed()
    };

    let hyphen = || {
        just(Token::Hyphen)
            .to(Hyphen)
            .to_spanned()
            .labelled_with(|| Token::Hyphen.to_string())
            .as_terminal()
    };

    let left_paren = || {
        just(Token::LeftParen)
            .to(LeftParen)
            .to_spanned()
            .labelled_with(|| Token::LeftParen.to_string())
            .as_terminal()
    };

    let right_paren = || {
        just(Token::RightParen)
            .to(RightParen)
            .to_spanned()
            .labelled_with(|| Token::RightParen.to_string())
            .as_terminal()
    };

    let comma = || {
        just(Token::Comma)
            .to(Comma)
            .to_spanned()
            .labelled_with(|| Token::Comma.to_string())
            .as_terminal()
    };

    let over = || {
        just(Token::Over)
            .to(Over)
            .to_spanned()
            .labelled_with(|| Token::Over.to_string())
            .as_terminal()
    };

    let next = || {
        just(Token::Next)
            .to(Next)
            .to_spanned()
            .labelled_with(|| Token::Next.to_string())
            .as_terminal()
    };

    let a = || {
        just(Token::A)
            .to(A)
            .to_spanned()
            .labelled_with(|| Token::A.to_string())
            .as_terminal()
    };

    let mr = || {
        just(Token::Mr)
            .to(Mr)
            .to_spanned()
            .labelled_with(|| Token::Mr.to_string())
            .as_terminal()
    };

    let mc = || {
        just(Token::Mc)
            .to(Mc)
            .to_spanned()
            .labelled_with(|| Token::Mc.to_string())
            .as_terminal()
    };

    let magic = || {
        just(Token::Magic)
            .to(Magic)
            .to_spanned()
            .labelled_with(|| Token::Magic.to_string())
            .as_terminal()
    };

    let ring = || {
        just(Token::Ring)
            .to(Ring)
            .to_spanned()
            .labelled_with(|| Token::Ring.to_string())
            .as_terminal()
    };

    let circle = || {
        just(Token::Circle)
            .to(Circle)
            .to_spanned()
            .labelled_with(|| Token::Circle.to_string())
            .as_terminal()
    };

    let star = || {
        just(Token::Star)
            .to(Star)
            .to_spanned()
            .labelled_with(|| Token::Star.to_string())
            .as_terminal()
    };

    let repeat = || {
        int()
            .then(star().or_not())
            .map(|(amount, star)| Repeat { amount, star })
    };

    let tog_variant = || {
        choice((
            just(Token::Tog)
                .to(TogVariant::Tog)
                .labelled_with(|| Token::Tog.to_string())
                .as_terminal(),
            just(Token::Together)
                .to(TogVariant::Together)
                .labelled_with(|| Token::Together.to_string())
                .as_terminal(),
        ))
        .to_spanned()
    };

    let inc_variant = || {
        choice((
            just(Token::Inc)
                .to(IncVariant::Inc)
                .labelled_with(|| Token::Inc.to_string())
                .as_terminal(),
            just(Token::Increase)
                .to(IncVariant::Increase)
                .labelled_with(|| Token::Increase.to_string())
                .as_terminal(),
        ))
        .to_spanned()
    };

    let dec_variant = || {
        choice((
            just(Token::Dec)
                .to(DecVariant::Dec)
                .labelled_with(|| Token::Dec.to_string())
                .as_terminal(),
            just(Token::Decrease)
                .to(DecVariant::Decrease)
                .labelled_with(|| Token::Decrease.to_string())
                .as_terminal(),
        ))
        .to_spanned()
    };

    let into_variant = || {
        choice((
            just(Token::In)
                .to(IntoVariant::In)
                .labelled_with(|| Token::In.to_string())
                .as_terminal(),
            just(Token::Into)
                .to(IntoVariant::Into)
                .labelled_with(|| Token::Into.to_string())
                .as_terminal(),
        ))
        .to_spanned()
    };

    let stitch_variant = || {
        choice((
            just(Token::St)
                .to(StitchVariant::St)
                .labelled_with(|| Token::St.to_string())
                .as_terminal(),
            just(Token::Stitch)
                .to(StitchVariant::Stitch)
                .labelled_with(|| Token::Stitch.to_string())
                .as_terminal(),
        ))
        .to_spanned()
    };

    let stitches_variant = || {
        choice((
            just(Token::Sts)
                .to(StitchesVariant::Sts)
                .labelled_with(|| Token::Sts.to_string())
                .as_terminal(),
            just(Token::Stitches)
                .to(StitchesVariant::Stitches)
                .labelled_with(|| Token::Stitches.to_string())
                .as_terminal(),
        ))
        .to_spanned()
    };

    let dec_over_suffix = || {
        over()
            .then(next().or_not())
            .then(int())
            .then(stitches_variant())
            .map(|(((over, next), amount), stitches)| DecOverSuffix {
                over,
                next,
                amount,
                stitches,
            })
            .boxed()
    };

    let magic_ring = || {
        choice((
            mr().map(MagicRingVariant::Mr),
            mc().map(MagicRingVariant::Mc),
            magic()
                .then(ring())
                .map(|(magic, ring)| MagicRingVariant::MagicRing { magic, ring }),
            magic()
                .then(circle())
                .map(|(magic, circle)| MagicRingVariant::MagicCircle { magic, circle }),
        ))
        .boxed()
    };

    let into_next_stitch_suffix = || {
        into_variant()
            .then(next())
            .then(stitch_variant())
            .map(|((into, next), stitch)| IntoNextStitchSuffix { into, next, stitch })
            .boxed()
    };

    let stitch_entry = || {
        let with_insertion = stitch_with_insertion()
            .then(
                choice((
                    int()
                        .then(tog_variant())
                        .map(|(amount, tog)| StitchSuffix::Tog { amount, tog }),
                    hyphen()
                        .then(inc_variant())
                        .map(|(hyphen, inc)| StitchSuffix::Inc { hyphen, inc }),
                    hyphen()
                        .then(dec_variant())
                        .then(dec_over_suffix().or_not())
                        .map(|((hyphen, dec), suffix)| match suffix {
                            None => StitchSuffix::Dec { hyphen, dec },
                            Some(over) => StitchSuffix::DecOver { hyphen, dec, over },
                        }),
                    into_next_stitch_suffix().map(StitchSuffix::IntoNextStitch),
                    into_variant().then(a().or_not()).then(magic_ring()).map(
                        |((into, a), magic_ring)| StitchSuffix::IntoMagicRing {
                            into,
                            a,
                            magic_ring,
                        },
                    ),
                ))
                .or_not(),
            )
            .map(|(stitch, suffix)| Instruction::Stitch {
                repeat: None,
                stitch,
                suffix,
            });

        let without_insertion = stitch_without_insertion().map(|stitch| Instruction::Stitch {
            repeat: None,
            stitch,
            suffix: None,
        });

        choice((without_insertion, with_insertion)).boxed()
    };

    let inc_entry = || {
        inc_variant()
            .map(|inc| Instruction::Inc { repeat: None, inc })
            .boxed()
    };

    let dec_entry = || {
        dec_variant()
            .then(dec_over_suffix().or_not())
            .map(|(dec, over)| Instruction::Dec {
                repeat: None,
                dec,
                over,
            })
            .boxed()
    };

    let instruction = || {
        repeat()
            .or_not()
            .then(choice((stitch_entry(), inc_entry(), dec_entry())))
            .map(|(repeat, instruction)| match instruction {
                Instruction::Stitch { stitch, suffix, .. } => Instruction::Stitch {
                    repeat,
                    stitch,
                    suffix,
                },
                Instruction::Inc { inc, .. } => Instruction::Inc { repeat, inc },
                Instruction::Dec { dec, over, .. } => Instruction::Dec { repeat, dec, over },
                otherwise => otherwise,
            })
            .boxed()
    };

    let group_into = || {
        let stitch = || {
            repeat()
                .or_not()
                .then(stitch_with_insertion())
                .map(|(repeat, stitch)| {
                    ListItem::Item(Instruction::Stitch {
                        repeat,
                        stitch,
                        suffix: None,
                    })
                })
        };

        left_paren()
            .then(stitch())
            .then(
                comma()
                    .map(ListItem::Separator)
                    .then(stitch())
                    .repeated()
                    .collect::<Vec<_>>()
                    .or_not(),
            )
            .then(right_paren())
            .map(|(((left_paren, head), tail), right_paren)| {
                (
                    left_paren,
                    std::iter::once(head)
                        .chain(
                            tail.into_iter()
                                .flatten()
                                .flat_map(|(comma, stitch)| [comma, stitch]),
                        )
                        .collect::<Vec<_>>(),
                    right_paren,
                )
            })
            .then(into_next_stitch_suffix())
            .map(
                |((left_paren, list, right_paren), into)| Instruction::GroupInto {
                    left_paren,
                    group: list,
                    right_paren,
                    into,
                },
            )
            .boxed()
    };

    choice((instruction(), group_into()))
}
