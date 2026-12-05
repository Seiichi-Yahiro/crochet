use chumsky::Parser;
use chumsky::combinator::MapWith;
use chumsky::extra::ParserExtra;
use chumsky::input::{Input, MapExtra};
use chumsky::prelude::{SimpleSpan, Spanned};

pub trait ParserExt<'src, I, O, E>: Parser<'src, I, O, E>
where
    I: Input<'src, Span=SimpleSpan>,
    E: ParserExtra<'src, I>,
{
    fn to_spanned(self) -> MapWith<Self, O, fn(O, &mut MapExtra<'src, '_, I, E>) -> Spanned<O>>
    where
        Self: Sized,
    {
        self.map_with(|value, extra| Spanned {
            inner: value,
            span: extra.span(),
        })
    }
}

impl<'src, I, O, E, T> ParserExt<'src, I, O, E> for T
where
    I: Input<'src, Span=SimpleSpan>,
    E: ParserExtra<'src, I>,
    T: Parser<'src, I, O, E>,
{}