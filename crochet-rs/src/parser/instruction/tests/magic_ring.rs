use super::*;
use crate::parser::utils::ListItem;
use std::assert_matches;

#[test]
fn parse_magic_ring_strings() {
    let cases = [
        "6sc in mr",
        "6 * sc into a mr",
        "10 dc in mc",
        "3 sc into magic ring",
        "3 hdc in a magic circle",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_group_into_magic_ring_strings() {
    let cases = [
        "(6sc) in mr",
        "(6 * sc) into a mr",
        "(10 dc) in mc",
        "(3 sc) into magic ring",
        "(3 hdc) in a magic circle",
        "(sc,2hdc,sc) in a magic circle",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok(), "\"{}\" failed", case);
    }
}

#[test]
fn parse_6_sc_in_mr() {
    let result = parse("6 sc in mr");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(6),
                    ..
                },
                star: None,
            }),
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Into(IntoSuffix::MagicRing {
                into: Spanned {
                    inner: IntoVariant::In,
                    ..
                },
                a: None,
                magic_ring: MagicRingVariant::Mr(Spanned { .. })
            }))
        })
    );
}

#[test]
fn parse_6_sc_into_a_magic_ring() {
    let result = parse("6 sc into a magic ring");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(RepeatMaybeStar {
                amount: Spanned {
                    inner: Integer(6),
                    ..
                },
                star: None,
            }),
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: Some(StitchSuffix::Into(IntoSuffix::MagicRing {
                into: Spanned {
                    inner: IntoVariant::Into,
                    ..
                },
                a: Some(Spanned { .. }),
                magic_ring: MagicRingVariant::MagicRing {
                    magic: Spanned { .. },
                    ring: Spanned { .. }
                }
            }))
        })
    );
}

#[test]
fn parse_lp6_scrp_in_mr() {
    let result = parse("(6 sc) into mr");
    assert_matches!(
        result,
        Ok(Instruction::ListInto {
            repeat: None,
            list: List {
                content: [ListItem::Item(RepeatedStitch {
                    repeat: Some(RepeatMaybeStar {
                        amount: Spanned {
                            inner: Integer(6),
                            ..
                        },
                        star: None,
                    }),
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
            into: IntoSuffix::MagicRing {
                into: Spanned {
                    inner: IntoVariant::Into,
                    ..
                },
                a: None,
                magic_ring: MagicRingVariant::Mr(Spanned { .. })
            },
        })
    );
}
