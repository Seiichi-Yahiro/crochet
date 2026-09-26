use crate::parser::instruction::parse_instruction;
use crate::pattern::{Pattern, PatternRow};
use nom::character::complete::{line_ending, space1};
use nom::combinator::{map, opt};
use nom::multi::{many1, separated_list1};
use nom::sequence::terminated;
use nom::{IResult, Parser};

fn parse_pattern_row(input: &str) -> IResult<&str, PatternRow> {
    let parser = terminated(separated_list1(space1, parse_instruction), opt(line_ending));
    map(parser, PatternRow::from).parse(input)
}

pub fn parse_pattern(input: &str) -> IResult<&str, Pattern> {
    let parser = many1(parse_pattern_row);
    map(parser, Pattern::from).parse(input)
}
