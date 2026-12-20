use super::*;
use std::assert_matches;

#[test]
fn parse_tog_strings() {
    let cases = [
        "2sc2tog",
        "2*sc2tog",
        "sc2tog",
        "2sc2together",
        "2*sc2together",
        "sc2together",
        "sl 5 tog",
        "5 * hdc 99 tog",
        "2 dc 10 together",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_dec_minus_strings() {
    let cases = [
        "2sc-dec",
        "2sc-decrease",
        "2*sc-dec",
        "2*sc-decrease",
        "sc-dec",
        "sc-decrease",
        "sc-dec over next 5 sts",
        "sc-dec over next 5 stitches",
        "sc-dec over 5 sts",
        "sc-dec over 5 stitches",
        "dc-decrease over next 5 sts",
        "ss-decrease over 5 stitches",
        "10 sl-dec over 10 sts",
        "10 * hdc-dec over next 10 sts",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_dec_strings() {
    let cases = [
        "dec",
        "2dec",
        "decrease",
        "2decrease",
        "2*dec",
        "2*decrease",
        "dec over next 5 sts",
        "dec over next 5 stitches",
        "dec over 5 sts",
        "dec over 5 stitches",
        "decrease over next 5 sts",
        "decrease over 5 stitches",
        "10 dec over 10 sts",
        "10 * dec over next 10 sts",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_sc2tog() {
    let result = parse("sc2tog");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Tog {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                tog: Spanned {
                    inner: TogVariant::Tog,
                    ..
                },
            })
        })
    );
}

#[test]
fn parse_40sc30together() {
    let result = parse("40sc30together");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(40),
                    ..
                },
                star: None,
            }),
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Tog {
                amount: Spanned {
                    inner: Integer(30),
                    ..
                },
                tog: Spanned {
                    inner: TogVariant::Together,
                    ..
                },
            })
        })
    );
}

#[test]
fn parse_sc_minus_dec() {
    let result = parse("sc-dec");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Dec {
                hyphen: Spanned { .. },
                dec: Spanned {
                    inner: DecVariant::Dec,
                    ..
                },
                over: None,
            })
        })
    );
}

#[test]
fn parse_sc_minus_decrease() {
    let result = parse("sc-decrease");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Dec {
                hyphen: Spanned { .. },
                dec: Spanned {
                    inner: DecVariant::Decrease,
                    ..
                },
                over: None,
            })
        })
    );
}

#[test]
fn parse_sc_minus_dec_over_next_2_sts() {
    let result = parse("sc-dec over next 2 sts");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Dec {
                hyphen: Spanned { .. },
                dec: Spanned {
                    inner: DecVariant::Dec,
                    ..
                },
                over: Some(DecOverSuffix {
                    over: Spanned { .. },
                    next: Some(_),
                    amount: Spanned {
                        inner: Integer(2),
                        ..
                    },
                    stitches: Spanned {
                        inner: StitchesVariant::Sts,
                        ..
                    }
                }),
            })
        })
    );
}

#[test]
fn parse_2_star_sc_minus_dec_over_next_2_stitches() {
    let result = parse("2 * sc-dec over next 2 stitches");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: Some(Spanned { .. }),
            }),
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Dec {
                hyphen: Spanned { .. },
                dec: Spanned {
                    inner: DecVariant::Dec,
                    ..
                },
                over: Some(DecOverSuffix {
                    over: Spanned { .. },
                    next: Some(_),
                    amount: Spanned {
                        inner: Integer(2),
                        ..
                    },
                    stitches: Spanned {
                        inner: StitchesVariant::Stitches,
                        ..
                    }
                }),
            })
        })
    );
}

#[test]
fn parse_sc_minus_dec_over_10_sts() {
    let result = parse("sc-dec over 10 sts");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Dec {
                hyphen: Spanned { .. },
                dec: Spanned {
                    inner: DecVariant::Dec,
                    ..
                },
                over: Some(DecOverSuffix {
                    over: Spanned { .. },
                    next: None,
                    amount: Spanned {
                        inner: Integer(10),
                        ..
                    },
                    stitches: Spanned {
                        inner: StitchesVariant::Sts,
                        ..
                    }
                }),
            })
        })
    );
}

#[test]
fn parse_dec() {
    let result = parse("dec");
    assert_matches!(
        result,
        Ok(Instruction::Dec {
            repeat: None,
            dec: Spanned {
                inner: DecVariant::Dec,
                ..
            },
            over: None,
        })
    );
}

#[test]
fn parse_decrease() {
    let result = parse("decrease");
    assert_matches!(
        result,
        Ok(Instruction::Dec {
            repeat: None,
            dec: Spanned {
                inner: DecVariant::Decrease,
                ..
            },
            over: None,
        })
    );
}

#[test]
fn parse_2dec() {
    let result = parse("2dec");
    assert_matches!(
        result,
        Ok(Instruction::Dec {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            dec: Spanned {
                inner: DecVariant::Dec,
                ..
            },
            over: None,
        })
    );
}

#[test]
fn parse_2dec_over_next_5_sts() {
    let result = parse("2 dec over next 5 sts");
    assert_matches!(
        result,
        Ok(Instruction::Dec {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            dec: Spanned { .. },
            over: Some(DecOverSuffix {
                over: Spanned { .. },
                next: Some(_),
                amount: Spanned {
                    inner: Integer(5),
                    ..
                },
                stitches: Spanned {
                    inner: StitchesVariant::Sts,
                    ..
                }
            }),
        })
    );
}

#[test]
fn parse_2dec_over_next_5_stitches() {
    let result = parse("2 dec over next 5 stitches");
    assert_matches!(
        result,
        Ok(Instruction::Dec {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            dec: Spanned { .. },
            over: Some(DecOverSuffix {
                over: Spanned { .. },
                next: Some(_),
                amount: Spanned {
                    inner: Integer(5),
                    ..
                },
                stitches: Spanned {
                    inner: StitchesVariant::Stitches,
                    ..
                }
            }),
        })
    );
}

#[test]
fn parse_2dec_over_5_sts() {
    let result = parse("2 dec over 5 sts");
    assert_matches!(
        result,
        Ok(Instruction::Dec {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            dec: Spanned { .. },
            over: Some(DecOverSuffix {
                over: Spanned { .. },
                next: None,
                amount: Spanned {
                    inner: Integer(5),
                    ..
                },
                stitches: Spanned {
                    inner: StitchesVariant::Sts,
                    ..
                }
            }),
        })
    );
}
