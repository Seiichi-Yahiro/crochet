use crate::parser::lexer::lex;
use crate::parser::tokens::{CrochetToken, Root as AST};
use ast_node::AstNode;
use cstree::build::Checkpoint;
use cstree::prelude::GreenNodeBuilder;
use cstree::syntax::ResolvedNode;
use std::collections::HashSet;
use std::ops::Range;

trait TokenSet: Sized {
    fn clone_with(&self, tokens: &[CrochetToken]) -> Self;
}

impl TokenSet for HashSet<CrochetToken> {
    fn clone_with(&self, tokens: &[CrochetToken]) -> Self {
        let mut set = self.clone();
        set.extend(tokens.into_iter());
        set
    }
}

#[derive(Debug)]
struct TokenInput<'str> {
    src: &'str str,
    pos: usize,
    tokens: Vec<(CrochetToken, Range<usize>)>,
}

impl<'src> TokenInput<'src> {
    fn new(src: &'src str) -> Self {
        let tokens = lex(src);

        Self {
            src,
            pos: 0,
            tokens,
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

    fn eat(&mut self, token: CrochetToken) -> Option<(CrochetToken, Range<usize>)> {
        if self.at(token) { self.advance() } else { None }
    }

    fn eat_one_of(&mut self, tokens: &[CrochetToken]) -> Option<(CrochetToken, Range<usize>)> {
        if self.at_one_of(tokens) {
            self.advance()
        } else {
            None
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ParseError {
    expected: Vec<CrochetToken>,
    span: Range<usize>,
}

#[derive(Debug, Clone)]
pub struct ParseResult {
    pub ast: AST,
    pub errors: Vec<ParseError>,
}

#[derive(Debug)]
pub struct Parser<'src> {
    input: TokenInput<'src>,
    builder: GreenNodeBuilder<'static, 'static, CrochetToken>,
    errors: Vec<ParseError>,
}

impl<'src> Parser<'src> {
    fn new(input: TokenInput<'src>) -> Self {
        Self {
            input,
            builder: GreenNodeBuilder::new(),
            errors: Vec::new(),
        }
    }

    fn eat_whitespace(&mut self) {
        if let Some((token, span)) = self.input.eat(CrochetToken::Whitespace) {
            self.builder.token(token, self.input.get_text(span));
        }
    }

    fn ate(&mut self, token: CrochetToken) -> bool {
        let Some((token, span)) = self.input.eat(token) else {
            return false;
        };

        self.builder.token(token, self.input.get_text(span));
        self.eat_whitespace();

        true
    }

    fn ate_one_of(&mut self, tokens: &[CrochetToken]) -> bool {
        let Some((token, span)) = self.input.eat_one_of(tokens) else {
            return false;
        };

        self.builder.token(token, self.input.get_text(span));
        self.eat_whitespace();

        true
    }

    fn expect(&mut self, token: CrochetToken, mut recovery_points: HashSet<CrochetToken>) {
        if self.ate(token) {
            return;
        }

        recovery_points.insert(token);
        self.recover_until(recovery_points, &[token]);

        self.ate(token);
    }

    fn expect_one_of(
        &mut self,
        tokens: &[CrochetToken],
        mut recovery_points: HashSet<CrochetToken>,
    ) {
        if self.ate_one_of(tokens) {
            return;
        }

        recovery_points.extend(tokens);
        self.recover_until(recovery_points, tokens);

        self.ate_one_of(tokens);
    }

    fn expected(&mut self, tokens: &[CrochetToken], recovery_points: HashSet<CrochetToken>) {
        self.recover_until(recovery_points, tokens);
    }

    fn recover_until(&mut self, recovery_points: HashSet<CrochetToken>, expected: &[CrochetToken]) {
        let mut consumed = Vec::new();

        while !recovery_points.contains(&self.input.peek()) {
            if let Some(token_and_span) = self.input.advance() {
                consumed.push(token_and_span);
            } else {
                break;
            }
        }

        if consumed.is_empty() {
            self.errors.push(ParseError {
                expected: expected.to_vec(),
                span: self.input.peek_span(),
            });

            return;
        }

        let error_span = consumed.first().unwrap().1.start..consumed.last().unwrap().1.end;

        self.with(CrochetToken::Error, |this| {
            for (token, span) in consumed {
                this.builder.token(token, this.input.get_text(span));
            }
        });

        self.errors.push(ParseError {
            expected: expected.to_vec(),
            span: error_span,
        });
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
            ast: AST::cast(&root).unwrap(),
            errors: self.errors,
        }
    }

    fn parse(&mut self) {
        self.with(CrochetToken::Root, |this| {
            this.eat_whitespace();
            this.parse_pattern(HashSet::from([CrochetToken::EOF]));
            this.expect(CrochetToken::EOF, HashSet::new());
        });
    }

    fn parse_pattern(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::Pattern, |this| {
            while !this.input.at(CrochetToken::EOF) {
                if this.ate(CrochetToken::Newline) {
                    continue;
                }

                this.parse_pattern_row(recovery_points.clone());
            }
        });
    }

    fn parse_pattern_row(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::PatternRow, |this| {
            this.parse_instruction_list(recovery_points.clone_with(&[CrochetToken::Newline]));

            if !this.input.at(CrochetToken::EOF) {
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
            this.parse_integer_literal(recovery_points.clone_with(&[CrochetToken::Star]));
            this.ate(CrochetToken::Star);
        });
    }

    fn parse_repeat_suffix(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.with(CrochetToken::RepeatSuffix, |this| {
            this.expect(
                CrochetToken::Star,
                recovery_points.clone_with(&[CrochetToken::Integer]),
            );

            this.parse_integer_literal(recovery_points);
        })
    }

    fn parse_instruction(&mut self, recovery_points: HashSet<CrochetToken>) {
        let checkpoint = self.builder.checkpoint();

        if self.input.at(CrochetToken::Integer) {
            self.parse_repeat_prefix(recovery_points.clone());
        }

        match self.input.peek() {
            CrochetToken::LeftParen => {
                self.parse_instruction_group(checkpoint, recovery_points);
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
                self.parse_stitch(checkpoint, recovery_points);
            }
            CrochetToken::Inc | CrochetToken::Increase => {
                self.parse_unspecified_increase(checkpoint, recovery_points);
            }
            CrochetToken::Dec | CrochetToken::Decrease => {
                self.parse_unspecified_decrease(checkpoint, recovery_points);
            }
            _ => {
                // Keep in sync with branches above
                self.expected(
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
    }

    fn parse_instruction_group(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<CrochetToken>,
    ) {
        self.with(CrochetToken::Parenthesized, |this| {
            this.expect(CrochetToken::LeftParen, recovery_points.clone());
            this.parse_instruction_list(recovery_points.clone_with(&[CrochetToken::RightParen]));
            this.expect(CrochetToken::RightParen, recovery_points.clone());
        });

        match self.input.peek() {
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
                this.parse_instruction(recovery_points.clone_with(&[CrochetToken::Comma]));

                if !this.ate(CrochetToken::Comma) {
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

        match self.input.peek() {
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
            recovery_points.clone_with(&[CrochetToken::Tog, CrochetToken::Together]),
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
            recovery_points.clone_with(&[
                CrochetToken::Inc,
                CrochetToken::Increase,
                CrochetToken::Dec,
                CrochetToken::Decrease,
            ]),
        );

        match self.input.peek() {
            CrochetToken::Inc | CrochetToken::Increase => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::IncreaseInstruction);

                self.expect_one_of(
                    &[CrochetToken::Inc, CrochetToken::Increase],
                    recovery_points,
                );

                self.builder.finish_node();
            }
            CrochetToken::Dec | CrochetToken::Decrease => {
                self.builder
                    .start_node_at(checkpoint, CrochetToken::DecreaseInstruction);

                self.expect_one_of(
                    &[CrochetToken::Dec, CrochetToken::Decrease],
                    recovery_points.clone(),
                );

                if self.input.at(CrochetToken::Over) {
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
            recovery_points.clone_with(&[CrochetToken::Over]),
        );

        if self.input.at(CrochetToken::Over) {
            self.parse_decrease_suffix(recovery_points);
        }

        self.builder.finish_node();
    }

    fn parse_decrease_suffix(&mut self, recovery_points: HashSet<CrochetToken>) {
        self.expect(
            CrochetToken::Over,
            recovery_points.clone_with(&[
                CrochetToken::Next,
                CrochetToken::Integer,
                CrochetToken::Sts,
                CrochetToken::Stitches,
            ]),
        );

        self.ate(CrochetToken::Next);

        self.parse_integer_literal(
            recovery_points.clone_with(&[CrochetToken::Sts, CrochetToken::Stitches]),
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
            recovery_points.clone_with(&[
                CrochetToken::Next,
                CrochetToken::A,
                CrochetToken::Mr,
                CrochetToken::Mc,
                CrochetToken::Magic,
            ]),
        );

        match self.input.peek() {
            CrochetToken::Next => {
                self.expect(CrochetToken::Next, recovery_points.clone());
                self.expect_one_of(&[CrochetToken::St, CrochetToken::Stitch], recovery_points);

                self.builder
                    .start_node_at(checkpoint, CrochetToken::StitchIntoInstruction);
                self.builder.finish_node();
            }
            CrochetToken::A => {
                self.expect(CrochetToken::A, recovery_points.clone());

                match self.input.peek() {
                    CrochetToken::Mr | CrochetToken::Mc => {
                        self.expect_one_of(&[CrochetToken::Mr, CrochetToken::Mc], recovery_points);
                    }
                    CrochetToken::Magic => {
                        self.expect(CrochetToken::Magic, recovery_points.clone());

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
                self.expect_one_of(&[CrochetToken::Mr, CrochetToken::Mc], recovery_points);

                self.builder
                    .start_node_at(checkpoint, CrochetToken::MagicRingInstruction);
                self.builder.finish_node();
            }
            CrochetToken::Magic => {
                self.expect(CrochetToken::Magic, recovery_points.clone());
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

pub fn parse(src: &str) -> ParseResult {
    let mut parser = Parser::new(TokenInput::new(src));
    parser.parse();
    parser.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use proptest::prelude::*;

    fn test_parse_with_roundtrip(input: &str) -> ParseResult {
        let result = parse(input);

        assert_eq!(
            result.ast.node().to_string(),
            input,
            "Roundtrip failed\n{:#?}",
            result.ast.node()
        );
        assert_eq!(
            result.errors,
            [],
            "Should not have errors\n{:#?}",
            result.ast.node()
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

        let result = parse(input);

        assert_eq!(
            result.ast.node().to_string(),
            input,
            "Roundtrip failed\n{:#?}",
            result.ast.node()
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
