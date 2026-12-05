use super::*;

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
        assert!(result.is_ok());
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
        assert!(result.is_ok());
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
        assert!(result.is_ok());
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
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok());
    }
}

#[test]
fn parse_inc() {
    let result = parse("inc");
    assert_matches!(
        result,
        Ok(Instruction::Inc {
            repeat: None,
            inc: Spanned { .. }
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
            inc: Spanned { .. }
        })
    );
}

#[test]
fn parse_2inc() {
    let result = parse("2inc");
    assert_matches!(
        result,
        Ok(Instruction::Inc {
            repeat: Some(Repeat {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            inc: Spanned { .. }
        })
    );
}

#[test]
fn parse_2increase() {
    let result = parse("2increase");
    assert_matches!(
        result,
        Ok(Instruction::Inc {
            repeat: Some(Repeat {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            inc: Spanned { .. }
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
            suffix: Some(StitchSuffix::IntoNextStitch(IntoNextStitchSuffix {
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
            suffix: Some(StitchSuffix::IntoNextStitch(IntoNextStitchSuffix {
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
            suffix: Some(StitchSuffix::IntoNextStitch(IntoNextStitchSuffix {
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
    let result = parse("(sc, 2hdc) in next st");
    assert_matches!(
        result,
        Ok(Instruction::GroupInto {
            left_paren: Spanned { .. },
            group: [
                ListItem::Item(Instruction::Stitch {
                    repeat: None,
                    stitch: Spanned {
                        inner: StitchKind::SingleCrochet,
                        ..
                    },
                    suffix: None
                }),
                ListItem::Separator(Spanned { inner: Comma, .. }),
                ListItem::Item(Instruction::Stitch {
                    repeat: Some(Repeat {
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
                    suffix: None
                })
            ],
            right_paren: Spanned { .. },
            into: IntoNextStitchSuffix {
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
        Ok(Instruction::GroupInto {
            left_paren: Spanned { .. },
            group: [ListItem::Item(Instruction::Stitch {
                repeat: None,
                stitch: Spanned {
                    inner: StitchKind::SingleCrochet,
                    ..
                },
                suffix: None
            }),],
            right_paren: Spanned { .. },
            into: IntoNextStitchSuffix {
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
