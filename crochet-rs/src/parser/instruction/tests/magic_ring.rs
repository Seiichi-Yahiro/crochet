use super::*;

#[test]
fn parse_magi_ring_strings() {
    let cases = [
        "6sc in mr",
        "6 * sc into a mr",
        "10 dc in mc",
        "3 sc into magic ring",
        "3 hdc in a magic circle",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok());
    }
}

#[test]
fn parse_6_sc_in_mr() {
    let result = parse("6 sc in mr");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(Repeat {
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
            suffix: Some(StitchSuffix::IntoMagicRing {
                into: Spanned {
                    inner: IntoVariant::In,
                    ..
                },
                a: None,
                magic_ring: MagicRingVariant::Mr(Spanned { .. })
            })
        })
    );
}

#[test]
fn parse_6_sc_into_a_magic_ring() {
    let result = parse("6 sc into a magic ring");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(Repeat {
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
            suffix: Some(StitchSuffix::IntoMagicRing {
                into: Spanned {
                    inner: IntoVariant::Into,
                    ..
                },
                a: Some(Spanned { .. }),
                magic_ring: MagicRingVariant::MagicRing {
                    magic: Spanned { .. },
                    ring: Spanned { .. }
                }
            })
        })
    );
}
