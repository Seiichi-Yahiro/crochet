use chumsky::prelude::*;
use std::fmt::Display;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Token<'src> {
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
    Integer(&'src str),
    NewLine,
    Unknown(&'src str),
}

impl<'src> Display for Token<'src> {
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
            Token::Integer(i) => i,
            Token::NewLine => "newline",
            Token::Unknown(s) => s,
        };

        write!(f, "{}", value)
    }
}

fn alpha1<'src>() -> impl Parser<'src, &'src str, &'src str> {
    any()
        .filter(char::is_ascii_alphabetic)
        .repeated()
        .at_least(1)
        .to_slice()
}

fn keyword_parser<'src>() -> impl Parser<'src, &'src str, Token<'src>> {
    alpha1().map::<Token<'src>, _>(|s| match s.to_lowercase().as_str() {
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
        _ => Token::Unknown(s),
    })
}

fn symbol_parser<'src>() -> impl Parser<'src, &'src str, Token<'src>> {
    any().to_slice().map(|s| match s {
        "," => Token::Comma,
        "-" => Token::Hyphen,
        "*" => Token::Star,
        "(" => Token::LeftParen,
        ")" => Token::RightParen,
        _ => Token::Unknown(s),
    })
}

fn integer_parser<'src>() -> impl Parser<'src, &'src str, Token<'src>> {
    text::digits(10).to_slice().map(Token::Integer)
}

fn token_parser<'src>() -> impl Parser<'src, &'src str, (Token<'src>, SimpleSpan)> {
    choice((integer_parser(), keyword_parser(), symbol_parser()))
        .map_with(|token, extra| (token, extra.span()))
}

fn lexer<'src>() -> impl Parser<'src, &'src str, Vec<(Token<'src>, SimpleSpan)>> {
    token_parser()
        .padded() // TODO this eats newlines
        .repeated()
        .collect()
}

impl<'src> Token<'src> {
    pub fn lex(input: &str) -> Vec<(Token<'_>, SimpleSpan)> {
        lexer()
            .parse(input)
            .into_output()
            .unwrap_or_else(Vec::default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                (Token::Integer("1230"), 0..4),
                (Token::Integer("0"), 5..6),
                (Token::Integer("007"), 7..10),
            ]
            .into_iter()
            .map(|(token, range)| (token, SimpleSpan::from(range)))
            .collect())
        )
    }

    #[test]
    fn should_lex_unknown() {
        let result = lexer().parse("ints !$haä").into_result();

        assert_eq!(
            result,
            Ok([
                (Token::Unknown("ints"), 0..4),
                (Token::Unknown("!"), 5..6),
                (Token::Unknown("$"), 6..7),
                (Token::Unknown("ha"), 7..9),
                (Token::Unknown("ä"), 9..11),
            ]
            .into_iter()
            .map(|(token, range)| (token, SimpleSpan::from(range)))
            .collect())
        )
    }
}
