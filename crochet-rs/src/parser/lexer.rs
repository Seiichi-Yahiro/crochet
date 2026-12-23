use chumsky::error::RichReason;
use chumsky::prelude::*;
use chumsky::text::{inline_whitespace, newline};
use std::fmt::Display;
use std::num::IntErrorKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenError {
    IntegerOverflow(String),
    UnknownKeyword(String),
    UnknownSymbol(String),
    Unknown,
}

impl Display for TokenError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(f, "{:?}", self)
    }
}

pub type Extra<'src> = extra::Err<Rich<'src, char, SimpleSpan, TokenError>>;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Token {
    // Keywords
    Sk,
    Ch,
    Ss,
    Sl,
    SlSt,
    Sc,
    Hdc,
    Dc,
    Tr,
    Dtr,
    Mr,
    Mc,
    Magic,
    Ring,
    Circle,
    A,
    Inc,
    Increase,
    Dec,
    Decrease,
    Tog,
    Together,
    Over,
    Next,
    Stitches,
    Stitch,
    Sts,
    St,
    Into,
    In,

    // Symbols
    Comma,
    Hyphen,
    Star,
    LeftParen,
    RightParen,

    // Other
    Integer(u32),
    NewLine,
    Error,
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Token::Sk => "sk",
            Token::Ch => "ch",
            Token::Ss => "ss",
            Token::Sl => "sl",
            Token::SlSt => "slst",
            Token::Sc => "sc",
            Token::Hdc => "hdc",
            Token::Dc => "dc",
            Token::Tr => "tr",
            Token::Dtr => "dtr",
            Token::Mr => "mr",
            Token::Mc => "mc",
            Token::Magic => "magic",
            Token::Ring => "ring",
            Token::Circle => "circle",
            Token::A => "a",
            Token::Inc => "inc",
            Token::Increase => "increase",
            Token::Dec => "dec",
            Token::Decrease => "decrease",
            Token::Tog => "tog",
            Token::Together => "together",
            Token::Over => "over",
            Token::Next => "next",
            Token::Stitches => "stitches",
            Token::Stitch => "stitch",
            Token::Sts => "sts",
            Token::St => "st",
            Token::Into => "into",
            Token::In => "in",
            Token::Comma => ",",
            Token::Hyphen => "-",
            Token::Star => "*",
            Token::LeftParen => "(",
            Token::RightParen => ")",
            Token::Integer(i) => &i.to_string(),
            Token::NewLine => "\\n",
            Token::Error => "error",
        };

        write!(f, "{}", value)
    }
}

fn alpha1<'src>() -> impl Parser<'src, &'src str, &'src str, Extra<'src>> {
    any()
        .filter(|ch: &char| ch.is_alphabetic())
        .repeated()
        .at_least(1)
        .to_slice()
}

fn keyword_parser<'src>() -> impl Parser<'src, &'src str, Token, Extra<'src>> {
    alpha1().validate(|s, extra, emitter| match s.to_lowercase().as_str() {
        "sk" => Token::Sk,
        "ch" => Token::Ch,
        "ss" => Token::Ss,
        "sl" => Token::Sl,
        "slst" => Token::SlSt,
        "sc" => Token::Sc,
        "hdc" => Token::Hdc,
        "dc" => Token::Dc,
        "tr" => Token::Tr,
        "dtr" => Token::Dtr,
        "mr" => Token::Mr,
        "mc" => Token::Mc,
        "magic" => Token::Magic,
        "ring" => Token::Ring,
        "circle" => Token::Circle,
        "a" => Token::A,
        "increase" => Token::Increase,
        "inc" => Token::Inc,
        "decrease" => Token::Decrease,
        "dec" => Token::Dec,
        "together" => Token::Together,
        "tog" => Token::Tog,
        "over" => Token::Over,
        "next" => Token::Next,
        "stitches" => Token::Stitches,
        "stitch" => Token::Stitch,
        "sts" => Token::Sts,
        "st" => Token::St,
        "into" => Token::Into,
        "in" => Token::In,
        _ => {
            emitter.emit(Rich::custom(
                extra.span(),
                TokenError::UnknownKeyword(s.to_string()),
            ));
            Token::Error
        }
    })
}

fn symbol_parser<'src>() -> impl Parser<'src, &'src str, Token, Extra<'src>> {
    any()
        .filter(char::is_ascii_punctuation)
        .to_slice()
        .validate(|s, extra, emitter| match s {
            "," => Token::Comma,
            "-" => Token::Hyphen,
            "*" => Token::Star,
            "(" => Token::LeftParen,
            ")" => Token::RightParen,
            _ => {
                emitter.emit(Rich::custom(
                    extra.span(),
                    TokenError::UnknownSymbol(s.to_string()),
                ));
                Token::Error
            }
        })
}

fn integer_parser<'src>() -> impl Parser<'src, &'src str, Token, Extra<'src>> {
    text::digits(10)
        .to_slice()
        .validate(
            |value: &'src str, extra, emitter| match value.parse::<u32>() {
                Ok(int) => Token::Integer(int),
                Err(error) => {
                    let parse_error = match error.kind() {
                        IntErrorKind::PosOverflow => TokenError::IntegerOverflow(value.to_string()),
                        _ => TokenError::Unknown,
                    };

                    emitter.emit(Rich::custom(extra.span(), parse_error));
                    Token::Error
                }
            },
        )
}

fn token_parser<'src>() -> impl Parser<'src, &'src str, (Token, SimpleSpan), Extra<'src>> {
    choice((
        integer_parser(),
        symbol_parser(),
        keyword_parser(),
        newline().to(Token::NewLine),
    ))
    .map_err(|err| Rich::custom(*err.span(), TokenError::Unknown))
    .recover_with(via_parser(any().to(Token::Error)))
    .map_with(|token, extra| (token, extra.span()))
}

fn lexer<'src>() -> impl Parser<'src, &'src str, Vec<(Token, SimpleSpan)>, Extra<'src>> {
    token_parser()
        .padded_by(inline_whitespace())
        .repeated()
        .collect()
}

impl Token {
    pub fn lex(input: &str) -> (Vec<(Token, SimpleSpan)>, Vec<(TokenError, SimpleSpan)>) {
        let (output, errors) = lexer().parse(input).into_output_errors();

        let errors = errors
            .into_iter()
            .map(|err| {
                (
                    match err.reason() {
                        RichReason::Custom(error) => error.clone(),
                        _ => TokenError::Unknown,
                    },
                    err.span().clone(),
                )
            })
            .collect();

        (output.unwrap_or_else(Vec::new), errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chumsky::error::RichReason;

    #[test]
    fn should_lex_stitch_keywords() {
        let result = lexer()
            .parse("sk ch slst ss sl sc hdc dc tr dtr")
            .into_result();

        assert_eq!(
            result,
            Ok([
                (Token::Sk, 0..2),
                (Token::Ch, 3..5),
                (Token::SlSt, 6..10),
                (Token::Ss, 11..13),
                (Token::Sl, 14..16),
                (Token::Sc, 17..19),
                (Token::Hdc, 20..23),
                (Token::Dc, 24..26),
                (Token::Tr, 27..29),
                (Token::Dtr, 30..33),
            ]
            .into_iter()
            .map(|(token, range)| (token, SimpleSpan::from(range)))
            .collect())
        )
    }

    #[test]
    fn should_lex_keywords() {
        let result = lexer()
            .parse("mr mc magic ring circle a inc increase dec decrease tog together over next stitches stitch sts st into in")
            .into_result();

        assert_eq!(
            result,
            Ok([
                (Token::Mr, 0..2),
                (Token::Mc, 3..5),
                (Token::Magic, 6..11),
                (Token::Ring, 12..16),
                (Token::Circle, 17..23),
                (Token::A, 24..25),
                (Token::Inc, 26..29),
                (Token::Increase, 30..38),
                (Token::Dec, 39..42),
                (Token::Decrease, 43..51),
                (Token::Tog, 52..55),
                (Token::Together, 56..64),
                (Token::Over, 65..69),
                (Token::Next, 70..74),
                (Token::Stitches, 75..83),
                (Token::Stitch, 84..90),
                (Token::Sts, 91..94),
                (Token::St, 95..97),
                (Token::Into, 98..102),
                (Token::In, 103..105)
            ]
            .into_iter()
            .map(|(token, range)| (token, SimpleSpan::from(range)))
            .collect())
        )
    }

    #[test]
    fn should_lex_symbols() {
        let result = lexer().parse(",(-)*").into_result();

        assert_eq!(
            result,
            Ok([
                (Token::Comma, 0..1),
                (Token::LeftParen, 1..2),
                (Token::Hyphen, 2..3),
                (Token::RightParen, 3..4),
                (Token::Star, 4..5),
            ]
            .into_iter()
            .map(|(token, range)| (token, SimpleSpan::from(range)))
            .collect())
        )
    }

    #[test]
    fn should_lex_digits() {
        let result = lexer().parse("1230 0 007").into_result();

        assert_eq!(
            result,
            Ok([
                (Token::Integer(1230), 0..4),
                (Token::Integer(0), 5..6),
                (Token::Integer(007), 7..10),
            ]
            .into_iter()
            .map(|(token, range)| (token, SimpleSpan::from(range)))
            .collect())
        )
    }

    #[test]
    fn should_lex_new_lines() {
        let result = lexer().parse("\n\r \r\n").into_result();

        assert_eq!(
            result,
            Ok([
                (Token::NewLine, 0..1),
                (Token::NewLine, 1..2),
                (Token::NewLine, 3..5),
            ]
            .into_iter()
            .map(|(token, range)| (token, SimpleSpan::from(range)))
            .collect())
        )
    }

    #[test]
    fn should_fail_on_valid_keyword_chain() {
        let (output, errors) = lexer().parse("scsc").into_output_errors();

        assert_eq!(output, Some(vec![(Token::Error, SimpleSpan::from(0..4))]));

        assert_eq!(
            errors
                .into_iter()
                .map(|err| err.reason().clone())
                .collect::<Vec<_>>(),
            vec![RichReason::Custom(TokenError::UnknownKeyword(
                "scsc".to_string()
            ))]
        )
    }

    #[test]
    fn should_fail_on_unknown_keyword() {
        let (output, errors) = lexer().parse("foo").into_output_errors();

        assert_eq!(output, Some(vec![(Token::Error, SimpleSpan::from(0..3))]));

        assert_eq!(
            errors
                .into_iter()
                .map(|err| err.reason().clone())
                .collect::<Vec<_>>(),
            vec![RichReason::Custom(TokenError::UnknownKeyword(
                "foo".to_string()
            ))]
        )
    }

    #[test]
    fn should_fail_on_unknown_symbol() {
        let (output, errors) = lexer().parse("@").into_output_errors();

        assert_eq!(output, Some(vec![(Token::Error, SimpleSpan::from(0..1))]));

        assert_eq!(
            errors
                .into_iter()
                .map(|err| err.reason().clone())
                .collect::<Vec<_>>(),
            vec![RichReason::Custom(TokenError::UnknownSymbol(
                "@".to_string()
            ))]
        )
    }

    #[test]
    fn should_fail_on_non_ascii_word() {
        let (output, errors) = lexer().parse("löl").into_output_errors();

        assert_eq!(output, Some(vec![(Token::Error, SimpleSpan::from(0..4))]));

        assert_eq!(
            errors
                .into_iter()
                .map(|err| err.reason().clone())
                .collect::<Vec<_>>(),
            vec![RichReason::Custom(TokenError::UnknownKeyword(
                "löl".to_string()
            ))]
        )
    }

    #[test]
    fn should_fail_on_unknown_char() {
        let (output, errors) = lexer().parse("💝").into_output_errors();

        assert_eq!(output, Some(vec![(Token::Error, SimpleSpan::from(0..4))]));

        assert_eq!(
            errors
                .into_iter()
                .map(|err| err.reason().clone())
                .collect::<Vec<_>>(),
            vec![RichReason::Custom(TokenError::Unknown)]
        )
    }
}
