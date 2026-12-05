use super::*;

#[test]
fn parse_stitch_strings() {
    let cases = [
        "sk", "ch", "slst", "sl", "ss", "sc", "hdc", "dc", "tr", "dtr", "2ch", "3*sc", "5 hdc",
        "100 * sk",
    ];

    for case in cases {
        let result = parse(case);
        assert!(result.is_ok());
    }
}

#[test]
fn parse_sk() {
    let result = parse("sk");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::Skip,
                ..
            },
            suffix: None
        })
    );
}

#[test]
fn parse_ch() {
    let result = parse("ch");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::Chain,
                ..
            },
            suffix: None
        })
    );
}

#[test]
fn parse_sc() {
    let result = parse("sc");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: None,
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: None
        })
    );
}

#[test]
fn parse_2sc() {
    let result = parse("2sc");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(Repeat {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: None
            }),
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: None
        })
    );
}

#[test]
fn parse_2_star_sc() {
    let result = parse("2 * sc");
    assert_matches!(
        result,
        Ok(Instruction::Stitch {
            repeat: Some(Repeat {
                amount: Spanned {
                    inner: Integer(2),
                    ..
                },
                star: Some(Spanned { inner: Star, .. })
            }),
            stitch: Spanned {
                inner: StitchKind::SingleCrochet,
                ..
            },
            suffix: None
        })
    );
}
