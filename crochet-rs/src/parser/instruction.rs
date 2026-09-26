use crate::parser;
use crate::pattern::instruction::Instruction;
use nom::branch::alt;
use nom::character::complete::{space0, u32 as parse_u32};
use nom::combinator::{map, opt, verify};
use nom::error::ParseError;
use nom::sequence::{pair, terminated};
use nom::{IResult, Parser};

fn u32_with_min<'a, E: ParseError<&'a str>>(
    min: u32,
) -> impl Parser<&'a str, Output=u32, Error=E> {
    verify(parse_u32::<&'a str, E>, move |&val| val >= min)
}

fn parse_magic_ring(input: &str) -> IResult<&str, Instruction> {
    let size_parser = terminated(u32_with_min(3), space0);
    let parser = terminated(size_parser, parser::keyword::mr);
    map(parser, Instruction::MagicRing).parse(input)
}

fn parse_stitch(input: &str) -> IResult<&str, Instruction> {
    let parse_repetition_prefix = terminated(u32_with_min(1), space0);
    let parse_optional_repetitions = map(opt(parse_repetition_prefix), |val| val.unwrap_or(1));

    let parser = pair(parse_optional_repetitions, parser::stitch::parse_stitch);

    map(parser, |(repetitions, stitch)| {
        Instruction::Stitch(stitch, repetitions)
    })
        .parse(input)
}

fn parse_stitch_x_inc(input: &str) -> IResult<&str, Instruction> {
    let parser = terminated(
        pair(parser::stitch::parse_stitch, u32_with_min(2)),
        parser::keyword::inc,
    );

    map(parser, |(stitch, amount)| {
        Instruction::Increase(stitch, amount)
    })
        .parse(input)
}

fn parse_stitch_x_tog(input: &str) -> IResult<&str, Instruction> {
    let parser = terminated(
        pair(parser::stitch::parse_stitch, u32_with_min(2)),
        parser::keyword::tog,
    );

    map(parser, |(stitch, amount)| {
        Instruction::Decrease(stitch, amount)
    })
        .parse(input)
}

pub fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    alt((
        parse_stitch_x_inc,
        parse_stitch_x_tog,
        parse_stitch,
        parse_magic_ring,
    ))
        .parse(input)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::pattern::stitch::Stitch;

    #[test]
    fn should_parse_6_mr() {
        let result = parse_instruction("6 mr");
        let expected = Ok(("", Instruction::MagicRing(6)));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_6mr() {
        let result = parse_instruction("6mr");
        let expected = Ok(("", Instruction::MagicRing(6)));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_not_parse_magic_ring_less_than_3() {
        let result = parse_instruction("2 mc");
        assert!(result.is_err());
    }

    #[test]
    fn should_parse_sc() {
        let result = parse_instruction("sc");
        let expected = Ok(("", Instruction::Stitch(Stitch::SingleCrochet, 1)));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_123_sc() {
        let result = parse_instruction("123 sc");
        let expected = Ok(("", Instruction::Stitch(Stitch::SingleCrochet, 123)));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_not_parse_stitch_with_0_repetitions() {
        let result = parse_instruction("0 sc");
        assert!(result.is_err());
    }

    #[test]
    fn should_parse_stitch_with_repetitions_without_space() {
        let result = parse_instruction("2sc");
        let expected = Ok(("", Instruction::Stitch(Stitch::SingleCrochet, 2)));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_not_parse_stitch_with_negative_repetitions() {
        let result = parse_instruction("-5 sc");
        assert!(result.is_err());
    }

    #[test]
    fn should_parse_sc2inc() {
        let result = parse_instruction("sc2inc");
        assert_eq!(
            result,
            Ok(("", Instruction::Increase(Stitch::SingleCrochet, 2)))
        );
    }

    #[test]
    fn should_parse_dc10inc() {
        let result = parse_instruction("dc10inc");
        assert_eq!(
            result,
            Ok(("", Instruction::Increase(Stitch::DoubleCrochet, 10)))
        );
    }

    #[test]
    fn should_partially_parse_sc1inc() {
        let result = parse_instruction("sc1inc");
        assert_eq!(
            result,
            Ok(("1inc", Instruction::Stitch(Stitch::SingleCrochet, 1)))
        );
    }

    #[test]
    fn should_partially_parse_scminus2inc() {
        let result = parse_instruction("sc-2inc");
        assert_eq!(
            result,
            Ok(("-2inc", Instruction::Stitch(Stitch::SingleCrochet, 1)))
        );
    }

    #[test]
    fn should_parse_sc2tog() {
        let result = parse_instruction("sc2tog");
        assert_eq!(
            result,
            Ok(("", Instruction::Decrease(Stitch::SingleCrochet, 2)))
        );
    }

    #[test]
    fn should_parse_dc10tog() {
        let result = parse_instruction("dc10tog");
        assert_eq!(
            result,
            Ok(("", Instruction::Decrease(Stitch::DoubleCrochet, 10)))
        );
    }

    #[test]
    fn should_partially_parse_sc1tog() {
        let result = parse_instruction("sc1tog");
        assert_eq!(
            result,
            Ok(("1tog", Instruction::Stitch(Stitch::SingleCrochet, 1)))
        );
    }

    #[test]
    fn should_partially_parse_scminus2tog() {
        let result = parse_instruction("sc-2tog");
        assert_eq!(
            result,
            Ok(("-2tog", Instruction::Stitch(Stitch::SingleCrochet, 1)))
        );
    }
}
