use crate::parser::ParseExtra;
use crate::parser::lexer::Token;
use crate::parser::terminal::{Comma, LeftParen, RightParen};
use chumsky::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParenthesisPair {
    pub left_paren: Spanned<LeftParen>,
    pub right_paren: Spanned<RightParen>,
}

impl ParenthesisPair {
    pub fn new(left_paren: Spanned<LeftParen>, right_paren: Spanned<RightParen>) -> Self {
        Self {
            left_paren,
            right_paren,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group<T> {
    pub content: T,
    pub parenthesis_pair: ParenthesisPair,
}

impl<T> Group<T> {
    pub fn new(content: T, parenthesis_pair: ParenthesisPair) -> Self {
        Self {
            content,
            parenthesis_pair,
        }
    }
}

pub type List<T> = Group<Vec<ListItem<T, Spanned<Comma>>>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListItem<I, S> {
    Item(I),
    Separator(S),
}

pub fn non_empty_vec_of<'src, I, Item, Separator>(
    item_p: impl Parser<'src, I, Item, ParseExtra<'src, I::Token>> + Clone,
    separator_p: impl Parser<'src, I, Separator, ParseExtra<'src, I::Token>> + Clone,
) -> impl Parser<'src, I, Vec<ListItem<Item, Separator>>, ParseExtra<'src, I::Token>> + Clone
where
    I: Input<'src, Token = Token, Span = SimpleSpan>,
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
