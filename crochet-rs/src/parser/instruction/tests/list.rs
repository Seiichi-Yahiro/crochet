use super::*;
use crate::parser::utils::ListItem;
use std::assert_matches;

#[test]
fn parse_list_strings() {
    let cases = [
        "2 * (2sc)",
        "2 * (2 * (2 * (2 * sc)))",
        "2 * (2 * (sc) in next st)",
        "(sc,hdc,dc,(sc, hdc, dc, (sc,hdc,dc)))",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_2_star_lp2_star_lpscrp_in_next_stcomma_skrp() {
    let result = parse("2 * (2 * (sc) in next st, sk)");
    assert_matches!(
        result,
        Ok(Instruction::List {
            repeat: Some(RepeatWithStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: Spanned { .. }
            }),
            list: List {
                content: [
                    ListItem::Item(Instruction::ListInto {
                        repeat: Some(RepeatWithStar {
                            amount: Spanned {
                                inner: Integer(2),
                                ..
                            },
                            star: Spanned { .. },
                        }),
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
                                inner: IntoVariant::In,
                                ..
                            },
                            next: Spanned { .. },
                            stitch: Spanned {
                                inner: StitchVariant::St,
                                ..
                            },
                        },
                    }),
                    ListItem::Separator(Spanned { .. }),
                    ListItem::Item(Instruction::Stitch {
                        repeat: None,
                        stitch: Spanned {
                            inner: StitchKind::Skip,
                            ..
                        },
                        suffix: None
                    })
                ],
                parenthesis_pair: ParenthesisPair {
                    left_paren: Spanned { .. },
                    right_paren: Spanned { .. },
                }
            },
        })
    );
}

#[test]
fn parse_2_star_lp2_star_lp2_star_lp2_star_sc_rprprp() {
    let result = parse("2 * (2 * (2 * (2 * sc)))");
    assert_matches!(
        result,
        Ok(Instruction::List {
            repeat: Some(RepeatWithStar {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: Spanned { .. }
            }),
            list: List {
                content: [ListItem::Item(Instruction::List {
                    repeat: Some(RepeatWithStar {
                        amount: Spanned {
                            inner: Integer(2),
                            ..
                        },
                        star: Spanned { .. }
                    }),
                    list: List {
                        content: [ListItem::Item(Instruction::List {
                            repeat: Some(RepeatWithStar {
                                amount: Spanned {
                                    inner: Integer(2),
                                    ..
                                },
                                star: Spanned { .. }
                            }),
                            list: List {
                                content: [ListItem::Item(Instruction::Stitch {
                                    repeat: Some(RepeatMaybeStar {
                                        amount: Spanned {
                                            inner: Integer(2),
                                            ..
                                        },
                                        star: Some(_)
                                    }),
                                    stitch: Spanned {
                                        inner: StitchKind::SingleCrochet,
                                        ..
                                    },
                                    suffix: None,
                                })],
                                parenthesis_pair: ParenthesisPair {
                                    left_paren: Spanned { .. },
                                    right_paren: Spanned { .. },
                                }
                            },
                        })],
                        parenthesis_pair: ParenthesisPair {
                            left_paren: Spanned { .. },
                            right_paren: Spanned { .. },
                        }
                    },
                })],
                parenthesis_pair: ParenthesisPair {
                    left_paren: Spanned { .. },
                    right_paren: Spanned { .. },
                }
            },
        })
    );
}
