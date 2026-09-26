use crate::parser::keyword;
use crate::pattern::stitch::Stitch;
use nom::branch::alt;
use nom::combinator::value;
use nom::{IResult, Parser};

fn parse_chain(input: &str) -> IResult<&str, Stitch> {
    value(Stitch::Chain, keyword::ch).parse(input)
}

fn parse_slip_stitch(input: &str) -> IResult<&str, Stitch> {
    let parser = alt((keyword::sl, keyword::ss));
    value(Stitch::SlipStitch, parser).parse(input)
}

fn parse_single_crochet(input: &str) -> IResult<&str, Stitch> {
    value(Stitch::SingleCrochet, keyword::sc).parse(input)
}

fn parse_half_double_crochet(input: &str) -> IResult<&str, Stitch> {
    value(Stitch::HalfDoubleCrochet, keyword::hdc).parse(input)
}

fn parse_double_crochet(input: &str) -> IResult<&str, Stitch> {
    value(Stitch::DoubleCrochet, keyword::dc).parse(input)
}

fn parse_treble_crochet(input: &str) -> IResult<&str, Stitch> {
    value(Stitch::TrebleCrochet, keyword::tr).parse(input)
}

pub fn parse_stitch(input: &str) -> IResult<&str, Stitch> {
    alt((
        parse_chain,
        parse_slip_stitch,
        parse_single_crochet,
        parse_half_double_crochet,
        parse_double_crochet,
        parse_treble_crochet,
    ))
    .parse(input)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn should_parse_ch() {
        let result = parse_stitch("ch");
        let expected = Ok(("", Stitch::Chain));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_sl() {
        let result = parse_stitch("sl");
        let expected = Ok(("", Stitch::SlipStitch));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_ss() {
        let result = parse_stitch("ss");
        let expected = Ok(("", Stitch::SlipStitch));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_sc() {
        let result = parse_stitch("sc");
        let expected = Ok(("", Stitch::SingleCrochet));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_hdc() {
        let result = parse_stitch("hdc");
        let expected = Ok(("", Stitch::HalfDoubleCrochet));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_dc() {
        let result = parse_stitch("dc");
        let expected = Ok(("", Stitch::DoubleCrochet));
        assert_eq!(result, expected);
    }

    #[test]
    fn should_parse_tr() {
        let result = parse_stitch("tr");
        let expected = Ok(("", Stitch::TrebleCrochet));
        assert_eq!(result, expected);
    }
}
