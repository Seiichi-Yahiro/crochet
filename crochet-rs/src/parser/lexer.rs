use crate::parser::tokens::CrochetToken;
use chumsky::Parser as ChumskyParser;
use chumsky::prelude::*;
use chumsky::text::{inline_whitespace, newline};
use std::ops::Range;

pub fn lexer<'src>() -> impl ChumskyParser<'src, &'src str, Vec<(CrochetToken, Range<usize>)>> {
    let alpha1 = any()
        .filter(|ch: &char| ch.is_alphabetic())
        .repeated()
        .at_least(1)
        .to_slice();

    let keyword = alpha1.map(|s: &str| match s.to_lowercase().as_str() {
        "sk" => CrochetToken::Sk,
        "ch" => CrochetToken::Ch,
        "ss" => CrochetToken::Ss,
        "sl" => CrochetToken::Sl,
        "slst" => CrochetToken::SlSt,
        "sc" => CrochetToken::Sc,
        "hdc" => CrochetToken::Hdc,
        "dc" => CrochetToken::Dc,
        "tr" => CrochetToken::Tr,
        "dtr" => CrochetToken::Dtr,
        "mr" => CrochetToken::Mr,
        "mc" => CrochetToken::Mc,
        "magic" => CrochetToken::Magic,
        "ring" => CrochetToken::Ring,
        "circle" => CrochetToken::Circle,
        "a" => CrochetToken::A,
        "increase" => CrochetToken::Increase,
        "inc" => CrochetToken::Inc,
        "decrease" => CrochetToken::Decrease,
        "dec" => CrochetToken::Dec,
        "together" => CrochetToken::Together,
        "tog" => CrochetToken::Tog,
        "over" => CrochetToken::Over,
        "next" => CrochetToken::Next,
        "stitches" => CrochetToken::Stitches,
        "stitch" => CrochetToken::Stitch,
        "sts" => CrochetToken::Sts,
        "st" => CrochetToken::St,
        "into" => CrochetToken::Into,
        "in" => CrochetToken::In,
        _ => CrochetToken::Unknown,
    });

    let symbol = any()
        .filter(char::is_ascii_punctuation)
        .to_slice()
        .map(|s| match s {
            "," => CrochetToken::Comma,
            "-" => CrochetToken::Hyphen,
            "*" => CrochetToken::Star,
            "(" => CrochetToken::LeftParen,
            ")" => CrochetToken::RightParen,
            _ => CrochetToken::Unknown,
        });

    let integer = text::digits(10).to_slice().to(CrochetToken::Integer);

    let token = choice((
        integer,
        symbol,
        keyword,
        inline_whitespace().at_least(1).to(CrochetToken::Whitespace),
        newline().to(CrochetToken::Newline),
        any().to(CrochetToken::Unknown),
    ))
    .map_with(|token, extra| {
        let span: SimpleSpan = extra.span();
        (token, span.into_range())
    });

    token
        .repeated()
        .collect::<Vec<_>>()
        .then(end().map_with(|_, extra| {
            let span: SimpleSpan = extra.span();
            (CrochetToken::EOF, span.into_range())
        }))
        .map(|(mut tokens, eof)| {
            tokens.push(eof);
            tokens
        })
}

pub fn lex(input: &str) -> Vec<(CrochetToken, Range<usize>)> {
    lexer().parse(input).into_output().unwrap_or_else(Vec::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn should_lex_stitch_keywords() {
        let result = lexer()
            .parse("sk ch slst ss sl sc hdc dc tr dtr")
            .into_result()
            .map(|vec| {
                vec.into_iter()
                    .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                    .collect()
            });

        assert_eq!(
            result,
            Ok(vec![
                (CrochetToken::Sk, 0..2),
                (CrochetToken::Ch, 3..5),
                (CrochetToken::SlSt, 6..10),
                (CrochetToken::Ss, 11..13),
                (CrochetToken::Sl, 14..16),
                (CrochetToken::Sc, 17..19),
                (CrochetToken::Hdc, 20..23),
                (CrochetToken::Dc, 24..26),
                (CrochetToken::Tr, 27..29),
                (CrochetToken::Dtr, 30..33),
            ])
        )
    }

    #[test]
    fn should_lex_keywords() {
        let result = lexer()
            .parse("mr mc magic ring circle a inc increase dec decrease tog together over next stitches stitch sts st into in")
            .into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });

        assert_eq!(
            result,
            Ok(vec![
                (CrochetToken::Mr, 0..2),
                (CrochetToken::Mc, 3..5),
                (CrochetToken::Magic, 6..11),
                (CrochetToken::Ring, 12..16),
                (CrochetToken::Circle, 17..23),
                (CrochetToken::A, 24..25),
                (CrochetToken::Inc, 26..29),
                (CrochetToken::Increase, 30..38),
                (CrochetToken::Dec, 39..42),
                (CrochetToken::Decrease, 43..51),
                (CrochetToken::Tog, 52..55),
                (CrochetToken::Together, 56..64),
                (CrochetToken::Over, 65..69),
                (CrochetToken::Next, 70..74),
                (CrochetToken::Stitches, 75..83),
                (CrochetToken::Stitch, 84..90),
                (CrochetToken::Sts, 91..94),
                (CrochetToken::St, 95..97),
                (CrochetToken::Into, 98..102),
                (CrochetToken::In, 103..105)
            ])
        )
    }

    #[test]
    fn should_lex_symbols() {
        let result = lexer().parse(",(-)*").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });

        assert_eq!(
            result,
            Ok(vec![
                (CrochetToken::Comma, 0..1),
                (CrochetToken::LeftParen, 1..2),
                (CrochetToken::Hyphen, 2..3),
                (CrochetToken::RightParen, 3..4),
                (CrochetToken::Star, 4..5),
            ])
        )
    }

    #[test]
    fn should_lex_digits() {
        let result = lexer().parse("1230 0 007").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });

        assert_eq!(
            result,
            Ok(vec![
                (CrochetToken::Integer, 0..4),
                (CrochetToken::Integer, 5..6),
                (CrochetToken::Integer, 7..10),
            ])
        )
    }

    #[test]
    fn should_lex_new_lines() {
        let result = lexer().parse("\n\r \r\n").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });

        assert_eq!(
            result,
            Ok(vec![
                (CrochetToken::Newline, 0..1),
                (CrochetToken::Newline, 1..2),
                (CrochetToken::Newline, 3..5),
            ])
        )
    }

    #[test]
    fn should_fail_on_valid_keyword_chain() {
        let result = lexer().parse("scsc").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });
        assert_eq!(result, Ok(vec![(CrochetToken::Unknown, 0..4)]));
    }

    #[test]
    fn should_fail_on_unknown_keyword() {
        let result = lexer().parse("foo").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });
        assert_eq!(result, Ok(vec![(CrochetToken::Unknown, 0..3)]));
    }

    #[test]
    fn should_fail_on_unknown_symbol() {
        let result = lexer().parse("@").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });
        assert_eq!(result, Ok(vec![(CrochetToken::Unknown, 0..1)]));
    }

    #[test]
    fn should_fail_on_non_ascii_word() {
        let result = lexer().parse("löl").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });
        assert_eq!(result, Ok(vec![(CrochetToken::Unknown, 0..4)]));
    }

    #[test]
    fn should_fail_on_unknown_char() {
        let result = lexer().parse("💝").into_result().map(|vec| {
            vec.into_iter()
                .filter(|(token, _)| !token.is_trivia() && *token != CrochetToken::EOF)
                .collect()
        });
        assert_eq!(result, Ok(vec![(CrochetToken::Unknown, 0..4)]));
    }
}
