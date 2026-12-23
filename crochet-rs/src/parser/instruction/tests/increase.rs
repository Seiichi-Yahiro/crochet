use super::*;
use crate::parser::utils::ListItem;
use std::assert_matches;

#[test]
fn parse_inc_minus_strings() {
    let cases = [
        "2sc-inc",
        "2sc-increase",
        "2*sc-inc",
        "2*sc-increase",
        "sc-inc",
        "sc-increase",
        "slst-inc",
        "5hdc-increase",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_inc_strings() {
    let cases = [
        "2inc",
        "2increase",
        "2*inc",
        "2*increase",
        "inc",
        "increase",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_into_stitch_strings() {
    let cases = [
        "sc in next st",
        "sc into next st",
        "sc in next stitch",
        "sc into next stitch",
        "2 sc in next st",
        "10 * hdc into next st",
        "5dc in next stitch",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_group_into_stitch_strings() {
    let cases = [
        "(sc) in next st",
        "(sc) into next st",
        "(sc) in next stitch",
        "(sc,sc,hdc) into next stitch",
        "(2 sc, dc, 100*ss) in next st",
        "(10 * hdc) into next st",
        "(5dc) in next stitch",
        "2 * (2sc) in next st",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_inc() {
    let result = parse("inc");
    assert_matches!(
        result,
        Ok(Instruction::Inc {
            repeat: None,
            inc: Spanned {
                inner: IncVariant::Inc,
                ..
            }
        })
    );
}

#[test]
fn parse_increase() {
    let result = parse("increase");
    assert_matches!(
        result,
        Ok(Instruction::Inc {
            repeat: None,
            inc: Spanned {
                inner: IncVariant::Increase,
                ..
            }
        })
    );
}

#[test]
fn parse_2inc() {
    let result = parse("2inc");
    assert_matches!(
        result,
        Ok(Instruction::Inc {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            inc: Spanned {
                inner: IncVariant::Inc,
                ..
            }
        })
    );
}

#[test]
fn parse_sc_minus_inc() {
    let result = parse("sc-inc");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Inc {
                hyphen: Spanned { .. },
                inc: Spanned {
                    inner: IncVariant::Inc,
                    ..
                },
            })
        })
    );
}

#[test]
fn parse_sc_minus_increase() {
    let result = parse("sc-increase");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Inc {
                hyphen: Spanned { .. },
                inc: Spanned {
                    inner: IncVariant::Increase,
                    ..
                },
            })
        })
    );
}

#[test]
fn parse_sc_in_next_st() {
    let result = parse("sc in next st");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Into(IntoSuffix::Stitch {
                into: Spanned {
                    inner: IntoVariant::In,
                    ..
                },
                next: Spanned { .. },
                stitch: Spanned {
                    inner: StitchVariant::St,
                    ..
                },
            }))
        })
    );
}

#[test]
fn parse_sc_in_next_stitch() {
    let result = parse("sc in next stitch");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Into(IntoSuffix::Stitch {
                into: Spanned {
                    inner: IntoVariant::In,
                    ..
                },
                next: Spanned { .. },
                stitch: Spanned {
                    inner: StitchVariant::Stitch,
                    ..
                },
            }))
        })
    );
}

#[test]
fn parse_sc_into_next_st() {
    let result = parse("sc into next st");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Into(IntoSuffix::Stitch {
                into: Spanned {
                    inner: IntoVariant::Into,
                    ..
                },
                next: Spanned { .. },
                stitch: Spanned {
                    inner: StitchVariant::St,
                    ..
                },
            }))
        })
    );
}

#[test]
fn parse_sc_2hdc_in_next_st() {
    let result = parse("2 * (sc, 2hdc) in next st");
    assert_matches!(
        result,
        Ok(Instruction::ListInto {
            repeat: Some(RepeatWithStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: Spanned { .. },
            }),
            list: List {
                content: [
                    ListItem::Item(RepeatedStitch {
                        repeat: None,
                        stitch: Spanned {
                            inner: StitchKind::SingleCrochet,
                            ..
                        },
                    }),
                    ListItem::Separator(Spanned { inner: Comma, .. }),
                    ListItem::Item(RepeatedStitch {
                        repeat: Some(RepeatMaybeStar {
                            amount: Spanned {
                                inner: Integer(2),
                                ..
                            },
                            star: None
                        }),
                        stitch: Spanned {
                            inner: StitchKind::HalfDoubleCrochet,
                            ..
                        },
                    })
                ],
                parenthesis_pair: ParenthesisPair {
                    left_paren: Spanned { .. },
                    right_paren: Spanned { .. },
                }
            },
            into: IntoSuffix::Stitch {
                into: Spanned {
                    inner: IntoVariant::In,
                    ..
                },
                next: Spanned { .. },
                stitch: Spanned {
                    inner: StitchVariant::St,
                    ..
                },
            },
        })
    );
}

#[test]
fn parse_sc_into_next_stitch() {
    let result = parse("(sc) into next stitch");
    assert_matches!(
        result,
        Ok(Instruction::ListInto {
            repeat: None,
            list: List {
                content: [ListItem::Item(RepeatedStitch {
                    repeat: None,
                    stitch: Spanned {
                        inner: StitchKind::SingleCrochet,
                        ..
                    },
                })],
                parenthesis_pair: ParenthesisPair {
                    left_paren: Spanned { .. },
                    right_paren: Spanned { .. },
                }
            },
            into: IntoSuffix::Stitch {
                into: Spanned {
                    inner: IntoVariant::Into,
                    ..
                },
                next: Spanned { .. },
                stitch: Spanned {
                    inner: StitchVariant::Stitch,
                    ..
                },
            },
        })
    );
}
