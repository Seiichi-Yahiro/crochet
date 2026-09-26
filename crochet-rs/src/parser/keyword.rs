use nom::IResult;
use nom::bytes::complete::tag_no_case;

pub fn ch(input: &str) -> IResult<&str, &str> {
    tag_no_case("ch")(input)
}

pub fn sl(input: &str) -> IResult<&str, &str> {
    tag_no_case("sl")(input)
}

pub fn ss(input: &str) -> IResult<&str, &str> {
    tag_no_case("ss")(input)
}

pub fn sc(input: &str) -> IResult<&str, &str> {
    tag_no_case("sc")(input)
}

pub fn hdc(input: &str) -> IResult<&str, &str> {
    tag_no_case("hdc")(input)
}

pub fn dc(input: &str) -> IResult<&str, &str> {
    tag_no_case("dc")(input)
}

pub fn tr(input: &str) -> IResult<&str, &str> {
    tag_no_case("tr")(input)
}

pub fn mr(input: &str) -> IResult<&str, &str> {
    tag_no_case("mr")(input)
}

pub fn inc(input: &str) -> IResult<&str, &str> {
    tag_no_case("inc")(input)
}

pub fn tog(input: &str) -> IResult<&str, &str> {
    tag_no_case("tog")(input)
}
