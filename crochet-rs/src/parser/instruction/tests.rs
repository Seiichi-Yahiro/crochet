mod decrease;
mod increase;
mod list;
mod magic_ring;
mod stitch;

use super::*;
use crate::parser::ParseError;
use chumsky::input::Stream;

fn parse(input: &str) -> Result<Instruction, Vec<Rich<'_, Token, SimpleSpan, ParseError>>> {
    let (tokens, _) = Token::lex(input);
    let eoi = SimpleSpan::from(input.len()..input.len());
    let stream = Stream::from_iter(tokens.into_iter()).map(eoi, |it| it);

    instruction_parser().parse(stream).into_result()
}

#[test]
fn generate_parser_diagram() {
    use std::fs::{create_dir_all, write};

    create_dir_all("docs/images").unwrap();
    write(
        "docs/images/instruction.svg",
        instruction_parser::<&[Token]>()
            .debug()
            .to_railroad_svg()
            .to_string(),
    )
    .unwrap();
}
