use crate::parser::Span;
use crate::parser::lexer::lex;
use crate::parser::tokens::{CrochetToken as Token, Root as AST};
use ast_node::AstNode;
use cstree::build::Checkpoint;
use cstree::prelude::GreenNodeBuilder;
use cstree::syntax::ResolvedNode;
use std::collections::HashSet;

trait TokenSet: Sized {
    fn clone_with(&self, tokens: &[Token]) -> Self;
}

impl TokenSet for HashSet<Token> {
    fn clone_with(&self, tokens: &[Token]) -> Self {
        let mut set = self.clone();
        set.extend(tokens.into_iter());
        set
    }
}

trait OneOrMany<T> {
    fn as_slice(&self) -> &[T];
}

impl OneOrMany<Token> for Token {
    fn as_slice(&self) -> &[Token] {
        std::slice::from_ref(self)
    }
}

impl OneOrMany<Token> for &[Token] {
    fn as_slice(&self) -> &[Token] {
        self
    }
}

impl<const N: usize> OneOrMany<Token> for &[Token; N] {
    fn as_slice(&self) -> &[Token] {
        *self
    }
}

#[derive(Debug)]
struct TokenInput<'str> {
    src: &'str str,
    pos: usize,
    tokens: Vec<(Token, Span)>,
}

impl<'src> TokenInput<'src> {
    fn new(src: &'src str, tokens: Vec<(Token, Span)>) -> Self {
        Self {
            src,
            pos: 0,
            tokens,
        }
    }

    fn peek(&self) -> Token {
        self.tokens
            .get(self.pos)
            .map(|(token, _)| *token)
            .unwrap_or(Token::EOF)
    }

    fn get_text(&self, span: Span) -> &'src str {
        &self.src[span]
    }

    fn advance(&mut self) -> Option<(Token, Span)> {
        let pair = self.tokens.get(self.pos).cloned();

        if pair.is_some() {
            self.pos += 1;
        }

        pair
    }

    fn at(&self, tokens: impl OneOrMany<Token>) -> bool {
        let tokens = tokens.as_slice();
        let next = self.peek();

        tokens.iter().any(|token| *token == next)
    }

    fn eat(&mut self, tokens: impl OneOrMany<Token>) -> Option<(Token, Span)> {
        if self.at(tokens) {
            self.advance()
        } else {
            None
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ParseError {
    pub expected: Vec<Token>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ParseResult {
    pub ast: AST,
    pub errors: Vec<ParseError>,
}

#[derive(Debug)]
pub struct Parser<'src> {
    input: TokenInput<'src>,
    builder: GreenNodeBuilder<'static, 'static, Token>,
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

    fn next_non_trivia_index(&self) -> Option<usize> {
        (self.input.pos..self.input.tokens.len())
            .find(|&i| self.input.tokens[i].0 != Token::Whitespace)
    }

    fn peek(&self) -> Token {
        self.next_non_trivia_index()
            .map(|i| self.input.tokens[i].0)
            .unwrap_or(Token::EOF)
    }

    fn peek_span(&self) -> Span {
        self.next_non_trivia_index()
            .map(|i| self.input.tokens[i].1.clone())
            .unwrap_or_else(|| self.input.src.len()..self.input.src.len())
    }

    fn at(&self, tokens: impl OneOrMany<Token>) -> bool {
        let next = self.peek();
        tokens.as_slice().iter().any(|token| *token == next)
    }

    fn eat_whitespace(&mut self) {
        while let Some((token, span)) = self.input.eat(Token::Whitespace) {
            self.builder.token(token, self.input.get_text(span));
        }
    }

    fn ate(&mut self, tokens: impl OneOrMany<Token>) -> bool {
        if !self.at(tokens) {
            return false;
        }

        self.eat_whitespace();

        let (token, span) = self.input.advance().unwrap();
        self.builder.token(token, self.input.get_text(span));

        true
    }

    fn expect(&mut self, tokens: impl OneOrMany<Token>, mut recovery_points: HashSet<Token>) {
        let tokens = tokens.as_slice();

        if self.ate(tokens) {
            return;
        }

        recovery_points.extend(tokens);
        self.recover_until(recovery_points, tokens);

        self.ate(tokens);
    }

    fn expected(&mut self, tokens: &[Token], recovery_points: HashSet<Token>) {
        self.recover_until(recovery_points, tokens);
    }

    fn recover_until(&mut self, recovery_points: HashSet<Token>, expected: &[Token]) {
        self.eat_whitespace();

        let mut consumed = Vec::new();

        while !recovery_points.contains(&self.peek()) {
            if let Some(token_and_span) = self.input.advance() {
                consumed.push(token_and_span);
            } else {
                break;
            }
        }

        if consumed.is_empty() {
            self.errors.push(ParseError {
                expected: expected.to_vec(),
                span: self.peek_span(),
            });

            return;
        }

        let error_span = {
            let start = consumed.first().unwrap().1.start;
            let end = consumed.last().unwrap().1.end;

            start..end
        };

        self.with(Token::Error, |this| {
            for (token, span) in consumed {
                this.builder.token(token, this.input.get_text(span));
            }
        });

        self.errors.push(ParseError {
            expected: expected.to_vec(),
            span: error_span,
        });
    }

    fn checkpoint(&mut self) -> Checkpoint {
        self.eat_whitespace();
        self.builder.checkpoint()
    }

    fn with<T>(&mut self, node: Token, f: impl FnOnce(&mut Self) -> T) -> T {
        self.eat_whitespace();
        self.builder.start_node(node);
        let result = f(self);
        self.builder.finish_node();
        result
    }

    fn finish(self) -> ParseResult {
        let (tree, cache) = self.builder.finish();
        let interner = cache.unwrap().into_interner().unwrap();
        let root = ResolvedNode::<Token>::new_root_with_resolver(tree, interner);

        ParseResult {
            ast: AST::cast(&root).unwrap(),
            errors: self.errors,
        }
    }

    fn parse(&mut self) {
        self.builder.start_node(Token::Root);

        self.parse_pattern(HashSet::from([Token::EOF]));

        self.expect(Token::EOF, HashSet::new());
        self.builder.finish_node();
    }

    fn parse_pattern(&mut self, recovery_points: HashSet<Token>) {
        self.with(Token::Pattern, |this| {
            while !this.at(Token::EOF) {
                if this.ate(Token::Newline) {
                    continue;
                }

                this.parse_pattern_row(recovery_points.clone());

                this.ate(Token::Newline);
            }
        });
    }

    fn parse_pattern_row(&mut self, recovery_points: HashSet<Token>) {
        self.with(Token::PatternRow, |this| {
            this.parse_instruction_list(recovery_points.clone_with(&[Token::Newline]));
        });
    }

    fn parse_integer_literal(&mut self, recovery_points: HashSet<Token>) {
        self.with(Token::IntegerLiteral, |this| {
            this.expect(Token::Integer, recovery_points);
        });
    }

    fn parse_repeat_prefix(&mut self, recovery_points: HashSet<Token>) {
        self.with(Token::RepeatPrefix, |this| {
            this.parse_integer_literal(recovery_points.clone_with(&[Token::Star]));
            this.ate(Token::Star);
        });
    }

    fn parse_repeat_suffix(&mut self, recovery_points: HashSet<Token>) {
        self.with(Token::RepeatSuffix, |this| {
            this.expect(Token::Star, recovery_points.clone_with(&[Token::Integer]));

            this.parse_integer_literal(recovery_points);
        })
    }

    fn parse_instruction(&mut self, recovery_points: HashSet<Token>) {
        let checkpoint = self.checkpoint();

        if self.at(Token::Integer) {
            self.parse_repeat_prefix(recovery_points.clone());
        }

        match self.peek() {
            Token::LeftParen => {
                self.parse_instruction_group(checkpoint, recovery_points);
            }
            Token::Sk
            | Token::Ch
            | Token::SlSt
            | Token::Sl
            | Token::Ss
            | Token::Sc
            | Token::Hdc
            | Token::Dc
            | Token::Tr
            | Token::Dtr => {
                self.parse_stitch(checkpoint, recovery_points);
            }
            Token::Inc | Token::Increase => {
                self.parse_unspecified_increase(checkpoint, recovery_points);
            }
            Token::Dec | Token::Decrease => {
                self.parse_unspecified_decrease(checkpoint, recovery_points);
            }
            _ => {
                // Keep in sync with branches above
                self.expected(
                    &[
                        Token::LeftParen,
                        Token::StitchLiteral,
                        Token::Inc,
                        Token::Increase,
                        Token::Dec,
                        Token::Decrease,
                    ],
                    recovery_points,
                );
            }
        }
    }

    fn parse_instruction_group(&mut self, checkpoint: Checkpoint, recovery_points: HashSet<Token>) {
        self.with(Token::Parenthesized, |this| {
            this.expect(Token::LeftParen, recovery_points.clone());
            this.parse_instruction_list(recovery_points.clone_with(&[Token::RightParen]));
            this.expect(Token::RightParen, recovery_points.clone());
        });

        match self.peek() {
            Token::Star => {
                self.builder
                    .start_node_at(checkpoint, Token::InstructionGroup);

                self.parse_repeat_suffix(recovery_points);

                self.builder.finish_node();
            }
            Token::In | Token::Into => {
                self.parse_into_suffix(checkpoint, recovery_points);
            }
            _ => {
                self.builder
                    .start_node_at(checkpoint, Token::InstructionGroup);
                self.builder.finish_node();
            }
        }
    }

    fn parse_instruction_list(&mut self, recovery_points: HashSet<Token>) {
        self.with(Token::List, |this| {
            loop {
                this.parse_instruction(recovery_points.clone_with(&[Token::Comma]));

                if !this.ate(Token::Comma) {
                    break;
                }
            }
        });
    }

    fn parse_stitch_literal(&mut self, recovery_points: HashSet<Token>) {
        self.with(Token::StitchLiteral, |this| {
            this.expect(
                &[
                    Token::Sk,
                    Token::Ch,
                    Token::SlSt,
                    Token::Sl,
                    Token::Ss,
                    Token::Sc,
                    Token::Hdc,
                    Token::Dc,
                    Token::Tr,
                    Token::Dtr,
                ],
                recovery_points,
            );
        });
    }

    fn parse_stitch(&mut self, checkpoint: Checkpoint, recovery_points: HashSet<Token>) {
        self.parse_stitch_literal(recovery_points.clone());

        match self.peek() {
            Token::Integer => {
                self.parse_stitch_together_suffix(recovery_points);

                self.builder
                    .start_node_at(checkpoint, Token::StitchTogetherInstruction);
                self.builder.finish_node();
            }
            Token::Hyphen => {
                self.parse_specified_increase_or_decrease(checkpoint, recovery_points);
            }
            Token::In | Token::Into => {
                self.parse_into_suffix(checkpoint, recovery_points);
            }
            _ => {
                self.builder
                    .start_node_at(checkpoint, Token::StitchInstruction);
                self.builder.finish_node();
            }
        }
    }

    fn parse_stitch_together_suffix(&mut self, recovery_points: HashSet<Token>) {
        self.parse_integer_literal(recovery_points.clone_with(&[Token::Tog, Token::Together]));

        self.expect(&[Token::Tog, Token::Together], recovery_points);
    }

    fn parse_specified_increase_or_decrease(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<Token>,
    ) {
        self.expect(
            Token::Hyphen,
            recovery_points.clone_with(&[Token::Inc, Token::Increase, Token::Dec, Token::Decrease]),
        );

        match self.peek() {
            Token::Inc | Token::Increase => {
                self.parse_unspecified_increase(checkpoint, recovery_points);
            }
            Token::Dec | Token::Decrease => {
                self.parse_unspecified_decrease(checkpoint, recovery_points);
            }
            _ => {
                // Keep in sync with branches above
                self.expected(
                    &[Token::Inc, Token::Increase, Token::Dec, Token::Decrease],
                    recovery_points,
                );
            }
        }
    }

    fn parse_unspecified_increase(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<Token>,
    ) {
        self.builder
            .start_node_at(checkpoint, Token::IncreaseInstruction);

        self.expect(&[Token::Inc, Token::Increase], recovery_points);

        self.builder.finish_node();
    }

    fn parse_unspecified_decrease(
        &mut self,
        checkpoint: Checkpoint,
        recovery_points: HashSet<Token>,
    ) {
        self.builder
            .start_node_at(checkpoint, Token::DecreaseInstruction);

        self.expect(
            &[Token::Dec, Token::Decrease],
            recovery_points.clone_with(&[Token::Over]),
        );

        if self.at(Token::Over) {
            self.parse_decrease_suffix(recovery_points);
        }

        self.builder.finish_node();
    }

    fn parse_decrease_suffix(&mut self, recovery_points: HashSet<Token>) {
        self.expect(
            Token::Over,
            recovery_points.clone_with(&[Token::Next, Token::Integer, Token::Sts, Token::Stitches]),
        );

        self.ate(Token::Next);

        self.parse_integer_literal(recovery_points.clone_with(&[Token::Sts, Token::Stitches]));

        self.expect(&[Token::Sts, Token::Stitches], recovery_points);
    }

    fn parse_into_suffix(&mut self, checkpoint: Checkpoint, recovery_points: HashSet<Token>) {
        self.expect(
            &[Token::In, Token::Into],
            recovery_points.clone_with(&[
                Token::Next,
                Token::A,
                Token::Mr,
                Token::Mc,
                Token::Magic,
            ]),
        );

        match self.peek() {
            Token::Next => {
                self.expect(Token::Next, recovery_points.clone());
                self.expect(&[Token::St, Token::Stitch], recovery_points);

                self.builder
                    .start_node_at(checkpoint, Token::StitchIntoInstruction);
                self.builder.finish_node();
            }
            Token::A => {
                self.expect(Token::A, recovery_points.clone());

                match self.peek() {
                    Token::Mr | Token::Mc => {
                        self.expect(&[Token::Mr, Token::Mc], recovery_points);
                    }
                    Token::Magic => {
                        self.expect(Token::Magic, recovery_points.clone());

                        self.expect(&[Token::Ring, Token::Circle], recovery_points);
                    }
                    _ => {
                        self.expected(&[Token::Mr, Token::Mc, Token::Magic], recovery_points);
                    }
                }

                self.builder
                    .start_node_at(checkpoint, Token::MagicRingInstruction);
                self.builder.finish_node();
            }
            Token::Mr | Token::Mc => {
                self.expect(&[Token::Mr, Token::Mc], recovery_points);

                self.builder
                    .start_node_at(checkpoint, Token::MagicRingInstruction);
                self.builder.finish_node();
            }
            Token::Magic => {
                self.expect(Token::Magic, recovery_points.clone());
                self.expect(&[Token::Ring, Token::Circle], recovery_points);

                self.builder
                    .start_node_at(checkpoint, Token::MagicRingInstruction);
                self.builder.finish_node();
            }
            _ => {
                self.expected(
                    &[Token::Next, Token::A, Token::Mr, Token::Mc, Token::Magic],
                    recovery_points,
                );
            }
        }
    }
}

pub fn parse_tokens(src: &str, tokens: Vec<(Token, Span)>) -> ParseResult {
    let mut parser = Parser::new(TokenInput::new(src, tokens));
    parser.parse();
    parser.finish()
}

pub fn parse_str(src: &str) -> ParseResult {
    parse_tokens(src, lex(src))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use proptest::prelude::*;

    #[test]
    #[ignore]
    fn create_instruction_railroad_diagram() {
        use railroad::*;

        let int = Terminal::new("integer".to_string());
        let star = Terminal::new("*".to_string());
        let next = Terminal::new("next".to_string());
        let hyphen = Terminal::new("-".to_string());
        let comma = Terminal::new(",".to_string());

        let unspecified_inc = Choice::new(vec![
            Terminal::new("inc".to_string()),
            Terminal::new("increase".to_string()),
        ]);

        let unspecified_dec = {
            let dec_choice = Choice::new(vec![
                Terminal::new("dec".to_string()),
                Terminal::new("decrease".to_string()),
            ]);

            let sts_choice = Choice::new(vec![
                Terminal::new("sts".to_string()),
                Terminal::new("stitches".to_string()),
            ]);

            let dec_suffix = Sequence::<Box<dyn Node>>::new(vec![
                Box::new(Terminal::new("over".to_string())),
                Box::new(Optional::new(next.clone())),
                Box::new(int.clone()),
                Box::new(sts_choice),
            ]);

            Sequence::<Box<dyn Node>>::new(vec![
                Box::new(dec_choice),
                Box::new(Optional::new(dec_suffix)),
            ])
        };

        let into_suffix = {
            let into_choice = Choice::new(vec![
                Terminal::new("in".to_string()),
                Terminal::new("into".to_string()),
            ]);

            let st_choice = Choice::new(vec![
                Terminal::new("st".to_string()),
                Terminal::new("stitch".to_string()),
            ]);

            let next_stitch =
                Sequence::<Box<dyn Node>>::new(vec![Box::new(next.clone()), Box::new(st_choice)]);

            let magic_ring_suffix = {
                let ring_or_circle = Choice::new(vec![
                    Terminal::new("ring".to_string()),
                    Terminal::new("circle".to_string()),
                ]);

                let magic_ring_circle = Sequence::<Box<dyn Node>>::new(vec![
                    Box::new(Terminal::new("magic".to_string())),
                    Box::new(ring_or_circle),
                ]);

                Sequence::<Box<dyn Node>>::new(vec![
                    Box::new(Optional::new(Terminal::new("a".to_string()))),
                    Box::new(Choice::<Box<dyn Node>>::new(vec![
                        Box::new(Terminal::new("mr".to_string())),
                        Box::new(Terminal::new("mc".to_string())),
                        Box::new(magic_ring_circle),
                    ])),
                ])
            };

            Sequence::<Box<dyn Node>>::new(vec![
                Box::new(into_choice),
                Box::new(Choice::<Box<dyn Node>>::new(vec![
                    Box::new(next_stitch),
                    Box::new(magic_ring_suffix),
                ])),
            ])
        };

        let with_stitch_kind = {
            let stitch_kind_choice = Choice::new(vec![
                Terminal::new("sk".to_string()),
                Terminal::new("ch".to_string()),
                Terminal::new("slst".to_string()),
                Terminal::new("sl".to_string()),
                Terminal::new("ss".to_string()),
                Terminal::new("sc".to_string()),
                Terminal::new("hdc".to_string()),
                Terminal::new("dc".to_string()),
                Terminal::new("tr".to_string()),
                Terminal::new("dtr".to_string()),
            ]);

            let together_suffix = {
                let tog_choice = Choice::new(vec![
                    Terminal::new("tog".to_string()),
                    Terminal::new("together".to_string()),
                ]);

                Sequence::<Box<dyn Node>>::new(vec![Box::new(int.clone()), Box::new(tog_choice)])
            };

            let specified_inc_or_dec_suffix = {
                Sequence::<Box<dyn Node>>::new(vec![
                    Box::new(hyphen),
                    Box::new(Choice::<Box<dyn Node>>::new(vec![
                        Box::new(NonTerminal::new("Increase".to_string())),
                        Box::new(NonTerminal::new("Decrease".to_string())),
                    ])),
                ])
            };

            Sequence::<Box<dyn Node>>::new(vec![
                Box::new(stitch_kind_choice),
                Box::new(Optional::new(Choice::<Box<dyn Node>>::new(vec![
                    Box::new(together_suffix),
                    Box::new(specified_inc_or_dec_suffix),
                    Box::new(NonTerminal::new("Into".to_string())),
                ]))),
            ])
        };

        let repeat_prefix = Sequence::<Box<dyn Node>>::new(vec![
            Box::new(int.clone()),
            Box::new(Optional::new(star.clone())),
        ]);

        let repeat_suffix = Sequence::new(vec![star, int.clone()]);

        let group = {
            let group_suffix = Choice::<Box<dyn Node>>::new(vec![
                Box::new(repeat_suffix),
                Box::new(LabeledBox::new(
                    into_suffix,
                    Comment::new("Into".to_string()),
                )),
            ]);

            Sequence::<Box<dyn Node>>::new(vec![
                Box::new(Terminal::new("(".to_string())),
                Box::new(Repeat::new(
                    NonTerminal::new("Instruction".to_string()), // TODO * or +?
                    comma,
                )),
                Box::new(Terminal::new(")".to_string())),
                Box::new(group_suffix),
            ])
        };

        let instruction = Sequence::<Box<dyn Node>>::new(vec![
            Box::new(Optional::new(repeat_prefix)),
            Box::new(Choice::<Box<dyn Node>>::new(vec![
                Box::new(group),
                Box::new(with_stitch_kind),
                Box::new(LabeledBox::new(
                    unspecified_inc,
                    Comment::new("Increase".to_string()),
                )),
                Box::new(LabeledBox::new(
                    unspecified_dec,
                    Comment::new("Decrease".to_string()),
                )),
            ])),
        ]);

        let labeled_instruction =
            LabeledBox::new(instruction, Comment::new("Instruction".to_string()));

        let dia = Diagram::new_with_stylesheet(labeled_instruction, &Theme::Light);

        let images_folder =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/images");
        let file_path = images_folder.join("instruction.svg");
        std::fs::write(file_path, dia.to_string()).expect("Unable to write svg file");
    }

    fn test_parse_with_roundtrip(input: &str) -> ParseResult {
        let result = parse_str(input);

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

        let result = parse_str(input);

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

    #[test]
    fn nodes_do_not_contain_leading_or_trailing_whitespaces() {
        let input = r"
             6  sc in a mr

             2    sc, sc - inc    ,    dec over  2  sts
        ";

        let result = parse_str(input);

        insta::assert_debug_snapshot!(result.ast.node());
    }
}
