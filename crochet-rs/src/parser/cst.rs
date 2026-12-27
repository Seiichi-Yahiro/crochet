use chumsky::Parser as ChumskyParser;
use chumsky::container::Seq;
use chumsky::prelude::*;
use chumsky::text::{inline_whitespace, newline};
use cstree::build::Checkpoint;
use cstree::prelude::GreenNodeBuilder;
use cstree::syntax::ResolvedNode;
use std::collections::HashSet;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, cstree::Syntax)]
#[repr(u32)]
pub enum CrochetToken {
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
    Integer,
    Whitespace,
    Newline,
    EOF,
    Unknown,
    Error,

    // Nodes
    Root,

    Pattern,
    PatternRow,

    Instruction,
    InstructionGroup,

    List,
    Parenthesized,

    StitchLiteral,
    IntegerLiteral,

    RepeatPrefix,
    RepeatSuffix,

    StitchInstruction,

    IncreaseInstruction,
    StitchIntoInstruction,

    DecreaseInstruction,
    StitchTogetherInstruction,

    MagicRingInstruction,
}

impl CrochetToken {
    fn is_trivia(self) -> bool {
        match self {
            CrochetToken::Whitespace => true,
            _ => false,
        }
    }

    fn lexer<'src>() -> impl ChumskyParser<'src, &'src str, Vec<(CrochetToken, Range<usize>)>> {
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

    fn lex(input: &str) -> Vec<(CrochetToken, Range<usize>)> {
        Self::lexer()
            .parse(input)
            .into_output()
            .unwrap_or_else(Vec::new)
    }
}

trait TokenSet {
    fn new_union(&self, tokens: &[CrochetToken]) -> Self
    where
        Self: Sized;
}

impl TokenSet for HashSet<CrochetToken> {
    fn new_union(&self, tokens: &[CrochetToken]) -> Self
    where
        Self: Sized,
    {
        let mut set = self.clone();
        set.extend(tokens.into_iter());
        set
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct ParseError {
    expected: Vec<CrochetToken>,
    span: Range<usize>,
}

#[derive(Debug)]
struct Parser<'src> {
    src: &'src str,
    pos: usize,
    tokens: Vec<(CrochetToken, Range<usize>)>,
    builder: GreenNodeBuilder<'static, 'static, CrochetToken>,
    errors: Vec<ParseError>,
    in_error: bool,
}

#[derive(Debug, Clone)]
struct ParseResult {
    root: ResolvedNode<CrochetToken>,
    errors: Vec<ParseError>,
}

impl<'src> Parser<'src> {
    fn new(input: &'src str) -> Self {
        let tokens = CrochetToken::lex(input);

        Self {
            src: input,
            pos: 0,
            tokens,
            builder: GreenNodeBuilder::new(),
            errors: Vec::new(),
            in_error: false,
        }
    }

    fn peek(&self) -> CrochetToken {
        self.tokens
            .get(self.pos)
            .map(|(token, _)| *token)
            .unwrap_or(CrochetToken::EOF)
    }

    fn peek_span(&self) -> Range<usize> {
        self.tokens
            .get(self.pos)
            .map(|(_, span)| span.clone())
            .unwrap_or_else(|| self.src.len()..self.src.len())
    }

    fn get_text(&self, span: Range<usize>) -> &'src str {
        &self.src[span]
    }

    fn advance(&mut self) -> Option<(CrochetToken, Range<usize>)> {
        let pair = self.tokens.get(self.pos).cloned();

        if pair.is_some() {
            self.pos += 1;
        }

        pair
    }

    fn at(&self, token: CrochetToken) -> bool {
        self.peek() == token
    }

    fn at_one_of(&self, tokens: &[CrochetToken]) -> bool {
        tokens.iter().any(|token| self.at(*token))
    }

    fn eat_trivia(&mut self) {
        while let Some((token, span)) = self.tokens.get(self.pos)
            && token.is_trivia()
        {
            self.builder.token(*token, self.get_text(span.clone()));
            self.pos += 1;
        }
    }

    fn eat_next(&mut self) -> bool {
        if let Some((token, span)) = self.advance() {
            self.in_error = false;
            self.builder.token(token, self.get_text(span));
            self.eat_trivia();
            true
        } else {
            false
        }
    }

    fn eat(&mut self, token: CrochetToken) -> bool {
        if self.at(token) {
            self.eat_next();
            true
        } else {
            false
        }
    }

    fn eat_one_of(&mut self, tokens: &[CrochetToken]) -> bool {
        if self.at_one_of(tokens) {
            self.eat_next();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token: CrochetToken, mut recovery_points: HashSet<CrochetToken>) {
        if self.eat(token) {
            return;
        }

        recovery_points.insert(token);
        self.recover_until(recovery_points, &[token]);

        self.eat(token);
    }

    fn expect_one_of(
        &mut self,
        tokens: &[CrochetToken],
        mut recovery_points: HashSet<CrochetToken>,
    ) {
        if self.eat_one_of(tokens) {
            return;
        }

        recovery_points.extend(tokens);
        self.recover_until(recovery_points, tokens);

        self.eat_one_of(tokens);
    }

    fn expected(&mut self, tokens: &[CrochetToken], recovery_points: HashSet<CrochetToken>) {
        self.recover_until(recovery_points, tokens);
    }

    fn recover_until(&mut self, recovery_points: HashSet<CrochetToken>, expected: &[CrochetToken]) {
        let mut consumed = Vec::new();

        while !recovery_points.contains_elem(&self.peek()) {
            if let Some(token_and_span) = self.advance() {
                consumed.push(token_and_span);
            } else {
                break;
            }
        }

        if consumed.is_empty() {
            if !self.in_error {
                self.in_error = true;

                self.errors.push(ParseError {
                    expected: expected.to_vec(),
                    span: self.peek_span(),
                })
            }

            return;
        }

        let error_span = consumed.first().unwrap().1.start..consumed.last().unwrap().1.end;

        self.with(CrochetToken::Error, |this| {
            for (token, span) in consumed {
                this.builder.token(token, this.get_text(span));
            }
        });

        if !self.in_error {
            self.in_error = true;

            self.errors.push(ParseError {
                expected: expected.to_vec(),
                span: error_span,
            })
        }
    }

    fn with<T>(&mut self, node: CrochetToken, f: impl FnOnce(&mut Self) -> T) -> T {
        self.builder.start_node(node);
        let result = f(self);
        self.builder.finish_node();
        result
    }

    fn finish(self) -> ParseResult {
        let (tree, cache) = self.builder.finish();
        let interner = cache.unwrap().into_interner().unwrap();
        let root = ResolvedNode::<CrochetToken>::new_root_with_resolver(tree, interner);

        ParseResult {
            root,
            errors: self.errors,
        }
    }

    fn parse(&mut self) {
        self.with(CrochetToken::Root, |this| {
            this.eat_trivia();
            this.parse_pattern(HashSet::from([CrochetToken::EOF]));
            this.expect(CrochetToken::EOF, HashSet::new());
        });
    }

    fn parse_pattern(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::Pattern, |this| {
            while !this.at(CrochetToken::EOF) {
                if this.eat(CrochetToken::Newline) {
                    continue;
                }

                this.parse_pattern_row(recovery_points.clone());
            }
        });
    }

    fn parse_pattern_row(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::PatternRow, |this| {
            this.parse_instruction_list(recovery_points.new_union(&[CrochetToken::Newline]));

            if !this.at(CrochetToken::EOF) {
                this.expect(CrochetToken::Newline, recovery_points);
            }
        });
    }

    fn parse_integer_literal(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::IntegerLiteral, |this| {
            this.expect(CrochetToken::Integer, recovery_points);
        });
    }

    fn parse_repeat_prefix(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::RepeatPrefix, |this| {
            this.parse_integer_literal(recovery_points.new_union(&[CrochetToken::Star]));
            this.eat(CrochetToken::Star);
        });
    }

    fn parse_repeat_suffix(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::RepeatSuffix, |this| {
            this.expect(
                CrochetToken::Star,
                recovery_points.new_union(&[CrochetToken::Integer]),
            );
            this.expect(CrochetToken::Integer, recovery_points);
        })
    }

    fn parse_instruction(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::Instruction, |this| {
            let checkpoint = this.builder.checkpoint();

            if this.at(CrochetToken::Integer) {
                this.parse_repeat_prefix(recovery_points.clone());
            }

            match this.peek() {
                CrochetToken::LeftParen => {
                    this.parse_instruction_group(checkpoint, recovery_points);
                }
                CrochetToken::Sk
                | CrochetToken::Ch
                | CrochetToken::SlSt
                | CrochetToken::Sl
                | CrochetToken::Ss
                | CrochetToken::Sc
                | CrochetToken::Hdc
                | CrochetToken::Dc
                | CrochetToken::Tr
                | CrochetToken::Dtr => {
                    this.parse_stitch(checkpoint, recovery_points);
                }
                CrochetToken::Inc | CrochetToken::Increase => {
                    this.parse_unspecified_increase(checkpoint, recovery_points);
                }
                CrochetToken::Dec | CrochetToken::Decrease => {
                    this.parse_unspecified_decrease(checkpoint, recovery_points);
                }
                _ => {
                    // Keep in sync with branches above
                    this.expected(
                        &[
                            CrochetToken::LeftParen,
                            CrochetToken::Sk,
                            CrochetToken::Ch,
                            CrochetToken::SlSt,
                            CrochetToken::Sl,
                            CrochetToken::Ss,
                            CrochetToken::Sc,
                            CrochetToken::Hdc,
                            CrochetToken::Dc,
                            CrochetToken::Tr,
                            CrochetToken::Dtr,
                            CrochetToken::Inc,
                            CrochetToken::Increase,
                            CrochetToken::Dec,
                            CrochetToken::Decrease,
                        ],
                        recovery_points,
                    );
                }
            }
        });
    }

    fn parse_instruction_group(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<CrochetToken>,
    ) {
        self.with(CrochetToken::Parenthesized, |this| {
            this.expect(CrochetToken::LeftParen, recovery_points.clone());
            this.parse_instruction_list(recovery_points.new_union(&[CrochetToken::RightParen]));
            this.expect(CrochetToken::RightParen, recovery_points.clone());
        });

        match self.peek() {
            CrochetToken::Star => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::InstructionGroup);

                self.parse_repeat_suffix(recovery_points);

                self.builder.finish_node();
            }
            CrochetToken::In | CrochetToken::Into => {
                self.parse_into_suffix(checkpoint, recovery_points);
            }
            _ => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::InstructionGroup);
                self.builder.finish_node();
            }
        }
    }

    fn parse_instruction_list(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::List, |this| {
            loop {
                this.parse_instruction(recovery_points.new_union(&[CrochetToken::Comma]));

                if !this.eat(CrochetToken::Comma) {
                    break;
                }
            }
        });
    }

    fn parse_stitch_literal(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::StitchLiteral, |this| {
            this.expect_one_of(
                &[
                    CrochetToken::Sk,
                    CrochetToken::Ch,
                    CrochetToken::SlSt,
                    CrochetToken::Sl,
                    CrochetToken::Ss,
                    CrochetToken::Sc,
                    CrochetToken::Hdc,
                    CrochetToken::Dc,
                    CrochetToken::Tr,
                    CrochetToken::Dtr,
                ],
                recovery_points,
            );
        });
    }

    fn parse_stitch(&mut self, checkpoint: Checkpoint, recovery_points: HashSet<CrochetToken>) {
        self.parse_stitch_literal(recovery_points.clone());

        match self.peek() {
            CrochetToken::Integer => {
                self.parse_stitch_together_suffix(recovery_points);

                self.builder
                    .start_node_at(checkpoint, CrochetToken::StitchTogetherInstruction);
                self.builder.finish_node();
            }
            CrochetToken::Hyphen => {
                self.parse_specified_increase_or_decrease(checkpoint, recovery_points);
            }
            CrochetToken::In | CrochetToken::Into => {
                self.parse_into_suffix(checkpoint, recovery_points);
            }
            _ => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::StitchInstruction);
                self.builder.finish_node();
            }
        }
    }

    fn parse_stitch_together_suffix(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.parse_integer_literal(
            recovery_points.new_union(&[CrochetToken::Tog, CrochetToken::Together]),
        );

        self.expect_one_of(
            &[CrochetToken::Tog, CrochetToken::Together],
            recovery_points,
        );
    }

    fn parse_specified_increase_or_decrease(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<CrochetToken>,
    ) {
        self.expect(
            CrochetToken::Hyphen,
            recovery_points.new_union(&[
                CrochetToken::Inc,
                CrochetToken::Increase,
                CrochetToken::Dec,
                CrochetToken::Decrease,
            ]),
        );

        match self.peek() {
            CrochetToken::Inc | CrochetToken::Increase => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::IncreaseInstruction);
                self.eat_next();
                self.builder.finish_node();
            }
            CrochetToken::Dec | CrochetToken::Decrease => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::DecreaseInstruction);

                self.eat_next();
                if self.at(CrochetToken::Over) {
                    self.parse_decrease_suffix(recovery_points);
                }

                self.builder.finish_node();
            }
            _ => {
                // Keep in sync with branches above
                self.expected(
                    &[
                        CrochetToken::Inc,
                        CrochetToken::Increase,
                        CrochetToken::Dec,
                        CrochetToken::Decrease,
                    ],
                    recovery_points,
                );
            }
        }
    }

    fn parse_unspecified_increase(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<CrochetToken>,
    ) {
        self.builder
            .start_node_at(checkpoint, CrochetToken::IncreaseInstruction);

        self.expect_one_of(
            &[CrochetToken::Inc, CrochetToken::Increase],
            recovery_points,
        );

        self.builder.finish_node();
    }

    fn parse_unspecified_decrease(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<CrochetToken>,
    ) {
        self.builder
            .start_node_at(checkpoint, CrochetToken::DecreaseInstruction);

        self.expect_one_of(
            &[CrochetToken::Dec, CrochetToken::Decrease],
            recovery_points.new_union(&[CrochetToken::Over]),
        );

        if self.at(CrochetToken::Over) {
            self.parse_decrease_suffix(recovery_points);
        }

        self.builder.finish_node();
    }

    fn parse_decrease_suffix(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.expect(
            CrochetToken::Over,
            recovery_points.new_union(&[
                CrochetToken::Next,
                CrochetToken::Integer,
                CrochetToken::Sts,
                CrochetToken::Stitches,
            ]),
        );

        self.eat(CrochetToken::Next);

        self.expect(
            CrochetToken::Integer,
            recovery_points.new_union(&[CrochetToken::Sts, CrochetToken::Stitches]),
        );

        self.expect_one_of(
            &[CrochetToken::Sts, CrochetToken::Stitches],
            recovery_points,
        );
    }

    fn parse_into_suffix(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<CrochetToken>,
    ) {
        self.expect_one_of(
            &[CrochetToken::In, CrochetToken::Into],
            recovery_points.new_union(&[
                CrochetToken::Next,
                CrochetToken::A,
                CrochetToken::Mr,
                CrochetToken::Mc,
                CrochetToken::Magic,
            ]),
        );

        match self.peek() {
            CrochetToken::Next => {
                self.eat_next();
                self.expect_one_of(&[CrochetToken::St, CrochetToken::Stitch], recovery_points);

                self.builder
                    .start_node_at(checkpoint, CrochetToken::StitchIntoInstruction);
                self.builder.finish_node();
            }
            CrochetToken::A => {
                self.eat_next();

                match self.peek() {
                    CrochetToken::Mr | CrochetToken::Mc => {
                        self.eat_next();
                    }
                    CrochetToken::Magic => {
                        self.eat_next();
                        self.expect_one_of(
                            &[CrochetToken::Ring, CrochetToken::Circle],
                            recovery_points,
                        );
                    }
                    _ => {
                        self.expected(
                            &[CrochetToken::Mr, CrochetToken::Mc, CrochetToken::Magic],
                            recovery_points,
                        );
                    }
                }

                self.builder
                    .start_node_at(checkpoint, CrochetToken::MagicRingInstruction);
                self.builder.finish_node();
            }
            CrochetToken::Mr | CrochetToken::Mc => {
                self.eat_next();

                self.builder
                    .start_node_at(checkpoint, CrochetToken::MagicRingInstruction);
                self.builder.finish_node();
            }
            CrochetToken::Magic => {
                self.eat_next();
                self.expect_one_of(&[CrochetToken::Ring, CrochetToken::Circle], recovery_points);

                self.builder
                    .start_node_at(checkpoint, CrochetToken::MagicRingInstruction);
                self.builder.finish_node();
            }
            _ => {
                self.expected(
                    &[
                        CrochetToken::Next,
                        CrochetToken::A,
                        CrochetToken::Mr,
                        CrochetToken::Mc,
                        CrochetToken::Magic,
                    ],
                    recovery_points,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use proptest::prelude::*;

    fn test_parse_with_roundtrip(input: &str) -> ParseResult {
        let mut parser = Parser::new(input);
        parser.parse();
        let result = parser.finish();

        assert_eq!(
            result.root.to_string(),
            input,
            "Roundtrip failed\n{:#?}",
            result.root
        );
        assert_eq!(
            result.errors,
            [],
            "Should not have errors\n{:#?}",
            result.root
        );

        result
    }

    #[test]
    fn parse_empty() {
        test_parse_with_roundtrip("");
    }

    proptest! {
        #[test]
        fn parse_plain_stitches(repetitions in "((0|2|10) \\*?)?", stitches in "sk|ch|slst|sl|ss|sc|hdc|dc|tr|dtr") {
            test_parse_with_roundtrip(&format!("{} {}", repetitions, stitches));
        }

        #[test]
        fn parse_decrease(repetitions in "((0|2|10) \\*?)?", stitch in "|sc-|ch-", dec in "dec|decrease", suffix in "|over (next)? (0|2|10) (sts|stitches)") {
            test_parse_with_roundtrip(&format!("{} {}{} {}", repetitions, stitch, dec, suffix));
        }

        #[test]
        fn parse_together(repetitions in "((0|2|10) \\*?)?", stitch in "sc|ch", amount in "0|2|10", tog in "tog|together") {
            test_parse_with_roundtrip(&format!("{} {}{}{}", repetitions, stitch, amount, tog));
        }

        #[test]
        fn parse_increase(repetitions in "((0|2|10) \\*?)?", stitch in "|sc-|ch-", inc in "inc|increase") {
            test_parse_with_roundtrip(&format!("{} {}{}", repetitions, stitch, inc));
        }

        #[test]
        fn parse_stitch_into_next_stitch(repetitions in "((0|2|10) \\*?)?", stitch in "sc|ch", into in "in|into", suffix in "st|stitch") {
            test_parse_with_roundtrip(&format!("{} {} {} next {}", repetitions, stitch, into, suffix));
        }

        #[test]
        fn parse_group_into_next_stitch(repetitions in "((0|2|10) \\*?)?", stitch in "sc|ch", into in "in|into", suffix in "st|stitch") {
            test_parse_with_roundtrip(&format!("{} ({}) {} next {}", repetitions, stitch, into, suffix));
        }

        #[test]
        fn parse_stitch_into_magic_ring(repetitions in "((0|2|10) \\*?)?", stitch in "sc|ch", into in "in|into", suffix in "a? (mr|mc|magic ring|magic circle)") {
            test_parse_with_roundtrip(&format!("{} {} {} {}", repetitions, stitch, into, suffix));
        }

        #[test]
        fn parse_group_into_magic_ring(repetitions in "((0|2|10) \\*?)?", stitch in "sc|ch", into in "in|into", suffix in "a? (mr|mc|magic ring|magic circle)") {
            test_parse_with_roundtrip(&format!("{} ({}) {} {}", repetitions, stitch, into, suffix));
        }

        #[test]
        fn parse_group_with_repetition_prefix(repetitions in "0|2|10") {
            test_parse_with_roundtrip(&format!("{} * (sc, inc)", repetitions));
        }

        #[test]
        fn parse_group_with_repetiton_suffix(repetitions in "0|2|10") {
            test_parse_with_roundtrip(&format!("(sc, inc) * {}", repetitions));
        }
    }

    #[test]
    fn parse_group() {
        test_parse_with_roundtrip("(sc, inc)");
    }

    #[test]
    fn parse_nested_group() {
        test_parse_with_roundtrip("(sc, 2 * (sc, (sc), (sc, sc) * 3))");
    }

    #[test]
    fn parse_pattern() {
        let input = r"
        6 sc in a mr
        sc, hdc, 2 * dc, hdc, sc
        2 sc in next st, inc, increase, (2 sc) in next stitch, sc-inc, sc-increase
        dec, decrease, sc-dec, sc-decrease, dec over 2 sts, decrease over next 2 stitches


        
        sc2tog, sc2together, 1 * (sc), (sc) * 1
        (sc, (hdc, (dc) in next st))
        ";

        test_parse_with_roundtrip(input);
    }

    #[test]
    fn it_has_parse_errors_for_all_instructions() {
        let input = r"
        6 sc mr
        scc, 2 sc in st, dec over 2
        ";

        let mut parser = Parser::new(input);
        parser.parse();
        let result = parser.finish();

        assert_eq!(
            result.root.to_string(),
            input,
            "Roundtrip failed\n{:#?}",
            result.root
        );

        assert_eq!(
            result
                .errors
                .iter()
                .map(|it| it.span.clone())
                .collect::<Vec<_>>(),
            [14..16, 25..28, 38..40, 52..53],
            "{:#?}",
            result.errors
        );
    }
}
