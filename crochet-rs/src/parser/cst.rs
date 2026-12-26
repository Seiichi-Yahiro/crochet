use chumsky::Parser as ChumskyParser;
use chumsky::prelude::*;
use chumsky::text::{inline_whitespace, newline};
use cstree::build::Checkpoint;
use cstree::prelude::GreenNodeBuilder;
use cstree::syntax::ResolvedNode;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, cstree::Syntax)]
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
    InstructionList,

    RepeatPrefix,
    RepeatSuffix,

    StitchKind, // TODO maybe StitchInstruction

    SpecifiedIncreaseInstruction,
    UnspecifiedIncreaseInstruction,
    StitchIntoInstruction,

    SpecifiedDecreaseInstruction,
    UnspecifiedDecreaseInstruction,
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

    fn eat_trivia(&mut self) {
        while let Some((kind, span)) = self.tokens.get(self.pos) {
            if !kind.is_trivia() {
                break;
            }

            self.builder.token(*kind, &self.src[span.clone()]);

            self.pos += 1;
        }
    }

    fn peek(&self, n: usize) -> CrochetToken {
        self.tokens
            .get(self.pos..)
            .and_then(|slice| {
                slice
                    .iter()
                    .filter(|(kind, _)| !kind.is_trivia())
                    .nth(n)
                    .map(|(kind, _)| *kind)
            })
            .unwrap_or(CrochetToken::EOF)
    }

    fn advance(&mut self) {
        if let Some((kind, span)) = self.tokens.get(self.pos) {
            self.builder.token(*kind, &self.src[span.clone()]);
            self.pos += 1;
            self.eat_trivia();
        }
    }

    fn at(&self, kind: CrochetToken) -> bool {
        self.peek(0) == kind
    }

    fn at_any(&self, kinds: &[CrochetToken]) -> bool {
        kinds.iter().any(|kind| self.at(*kind))
    }

    fn eat(&mut self, kind: CrochetToken) -> bool {
        if self.at(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn eat_any(&mut self, kinds: &[CrochetToken]) -> bool {
        if self.at_any(kinds) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn current_span(&self) -> Range<usize> {
        self.tokens
            .get(self.pos)
            .map(|(_, span)| span.clone())
            .unwrap_or(self.src.len()..self.src.len())
    }

    fn expect(&mut self, kind: CrochetToken) {
        if !self.eat(kind) {
            self.expected(&[kind])
        }
    }

    fn expect_one_of(&mut self, kinds: &[CrochetToken]) {
        if !self.eat_any(kinds) {
            self.expected(kinds);
        }
    }

    fn expected(&mut self, kinds: &[CrochetToken]) {
        self.in_error = true;

        self.errors.push(ParseError {
            expected: kinds.to_vec(),
            span: self.current_span(),
        });
    }

    fn recover_until(&mut self, anchors: &[CrochetToken]) {
        // TODO what if nothing was added?
        self.builder.start_node(CrochetToken::Error);

        loop {
            let next = self.peek(0);

            if next == CrochetToken::EOF {
                break;
            }

            if anchors.contains(&next) {
                self.in_error = false;
                break;
            }

            self.advance();
        }

        self.builder.finish_node();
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
        self.builder.start_node(CrochetToken::Root);

        self.eat_trivia();
        self.parse_pattern();

        self.builder.finish_node();
    }

    fn parse_pattern(&mut self) {
        self.builder.start_node(CrochetToken::Pattern);

        while !self.at(CrochetToken::EOF) {
            if self.eat(CrochetToken::Newline) {
                continue;
            }

            self.parse_pattern_row();
        }

        self.builder.finish_node();
    }

    fn parse_pattern_row(&mut self) {
        self.builder.start_node(CrochetToken::PatternRow);

        self.parse_instruction_list();

        // TODO
        /* loop {
            self.parse_instruction();

            if self.in_error {
                self.recover_until(&[CrochetToken::Comma, CrochetToken::Newline]);
            }

            if !self.eat(CrochetToken::Comma) {
                break;
            }
        }*/

        if !self.at(CrochetToken::EOF) {
            self.expect(CrochetToken::Newline);

            if self.in_error {
                self.recover_until(&[CrochetToken::Newline]);
            }
        }

        self.builder.finish_node();
    }

    fn parse_instruction(&mut self) {
        // TODO
        /*if self.peek(0).is_none() {
            return;
        };*/

        let checkpoint = self.builder.checkpoint();

        if self.at(CrochetToken::Integer) {
            self.builder.start_node(CrochetToken::RepeatPrefix);
            self.advance();
            self.eat(CrochetToken::Star);
            self.builder.finish_node();
        }

        if self.at(CrochetToken::LeftParen) {
            self.parse_instruction_group(checkpoint);
            return;
        }

        self.builder
            .start_node_at(checkpoint, CrochetToken::Instruction);

        match self.peek(0) {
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
                self.parse_stitch();
            }
            CrochetToken::Inc | CrochetToken::Increase => {
                self.parse_unspecified_increase();
            }
            CrochetToken::Dec | CrochetToken::Decrease => {
                self.parse_unspecified_decrease();
            }
            _ => {
                // Keep in sync with branches above
                self.expected(&[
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
                ]);
            }
        }

        self.builder.finish_node();
    }

    fn parse_instruction_group(&mut self, checkpoint: Checkpoint) {
        self.expect(CrochetToken::LeftParen);
        self.parse_instruction_list();
        self.expect(CrochetToken::RightParen);

        match self.peek(0) {
            CrochetToken::Star => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::InstructionGroup);

                self.builder.start_node(CrochetToken::RepeatSuffix);
                self.advance();
                self.expect(CrochetToken::Integer);
                self.builder.finish_node();

                self.builder.finish_node();
            }
            CrochetToken::In | CrochetToken::Into => {
                self.parse_into_suffix(checkpoint);
            }
            _ => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::InstructionGroup);
                self.builder.finish_node();
            }
        }
    }

    fn parse_instruction_list(&mut self) {
        self.builder.start_node(CrochetToken::InstructionList);

        while !self.at_any(&[CrochetToken::RightParen, CrochetToken::EOF]) {
            self.parse_instruction();

            // TODO recover

            if !self.eat(CrochetToken::Comma) {
                break;
            }
        }

        self.builder.finish_node();
    }

    fn parse_stitch_kind(&mut self) {
        self.builder.start_node(CrochetToken::StitchKind);
        self.advance(); // parse stitch
        self.builder.finish_node();
    }

    fn parse_stitch(&mut self) {
        let checkpoint = self.builder.checkpoint();

        self.parse_stitch_kind();

        match self.peek(0) {
            CrochetToken::Integer => {
                self.parse_stitch_together(checkpoint);
            }
            CrochetToken::Hyphen => {
                self.parse_specified_increase_or_decrease(checkpoint);
            }
            CrochetToken::In | CrochetToken::Into => {
                self.parse_into_suffix(checkpoint);
            }
            _ => {
                // OK
            }
        }
    }

    fn parse_stitch_together(&mut self, checkpoint: Checkpoint) {
        self.builder
            .start_node_at(checkpoint, CrochetToken::StitchTogetherInstruction);

        self.advance(); // integer
        self.expect_one_of(&[CrochetToken::Tog, CrochetToken::Together]);

        self.builder.finish_node();
    }

    fn parse_specified_increase_or_decrease(&mut self, checkpoint: Checkpoint) {
        self.advance(); // hyphen

        match self.peek(0) {
            CrochetToken::Inc | CrochetToken::Increase => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::SpecifiedIncreaseInstruction);
                self.advance();
                self.builder.finish_node();
            }
            CrochetToken::Dec | CrochetToken::Decrease => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::SpecifiedDecreaseInstruction);
                self.advance();
                self.parse_decrease_suffix();
                self.builder.finish_node();
            }
            _ => {
                // Keep in sync with branches above
                self.expected(&[
                    CrochetToken::Inc,
                    CrochetToken::Increase,
                    CrochetToken::Dec,
                    CrochetToken::Decrease,
                ]);
            }
        }
    }

    fn parse_unspecified_increase(&mut self) {
        self.builder
            .start_node(CrochetToken::UnspecifiedIncreaseInstruction);
        self.advance();
        self.builder.finish_node();
    }

    fn parse_unspecified_decrease(&mut self) {
        self.builder
            .start_node(CrochetToken::UnspecifiedDecreaseInstruction);
        self.advance();
        self.parse_decrease_suffix();
        self.builder.finish_node();
    }

    fn parse_decrease_suffix(&mut self) {
        if !self.eat(CrochetToken::Over) {
            return;
        }

        self.eat(CrochetToken::Next);
        self.expect(CrochetToken::Integer);
        self.expect_one_of(&[CrochetToken::Sts, CrochetToken::Stitches]);
    }

    fn parse_into_suffix(&mut self, checkpoint: Checkpoint) {
        self.expect_one_of(&[CrochetToken::In, CrochetToken::Into]);

        if self.eat(CrochetToken::Next) {
            self.builder
                .start_node_at(checkpoint, CrochetToken::StitchIntoInstruction);
            self.expect_one_of(&[CrochetToken::St, CrochetToken::Stitch]);
        } else {
            self.builder
                .start_node_at(checkpoint, CrochetToken::MagicRingInstruction);
            self.parse_magic_ring_suffix();
        }

        self.builder.finish_node();
    }

    fn parse_magic_ring_suffix(&mut self) {
        self.eat(CrochetToken::A);

        if self.eat_any(&[CrochetToken::Mr, CrochetToken::Mc]) {
            return;
        }

        if self.eat(CrochetToken::Magic) {
            self.expect_one_of(&[CrochetToken::Ring, CrochetToken::Circle]);
            return;
        }

        self.expected(&[CrochetToken::Mr, CrochetToken::Mc, CrochetToken::Magic]);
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

        assert_eq!(result.root.to_string(), input, "{:#?}", result.root);

        assert_eq!(result.errors, [], "{:#?}", result.root);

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
}
