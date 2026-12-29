use crate::parser::cst::parse_tokens;
use crate::parser::lexer::lex;
use crate::parser::tokens::CrochetToken;
use itertools::Itertools;
use serde::Serialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

#[derive(Debug, Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CodeMirrorClass {
    Number,
    Stitch,
    Keyword,
    Unknown,
}

#[derive(Debug, Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeMirrorToken {
    from: usize,
    to: usize,
    class_name: CodeMirrorClass,
}

#[derive(Debug, Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    Hint,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeMirrorDiagnostic {
    from: usize,
    to: usize,
    severity: Severity,
    message: String,
}

#[derive(Debug, Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeMirrorParseResult {
    tokens: Vec<CodeMirrorToken>,
    diagnostics: Vec<CodeMirrorDiagnostic>,
}

#[wasm_bindgen]
pub fn parse_crochet(input: &str) -> Result<Ts<CodeMirrorParseResult>, JsError> {
    let tokens = lex(input);
    let mapper = Utf16Mapper::new(input);

    let code_mirror_tokens = tokens
        .iter()
        .filter_map(|(token, span)| match *token {
            CrochetToken::Integer => Some((span, CodeMirrorClass::Number)),
            CrochetToken::Sk
            | CrochetToken::Ch
            | CrochetToken::Ss
            | CrochetToken::Sl
            | CrochetToken::SlSt
            | CrochetToken::Sc
            | CrochetToken::Hdc
            | CrochetToken::Dc
            | CrochetToken::Tr
            | CrochetToken::Dtr => Some((span, CodeMirrorClass::Stitch)),
            CrochetToken::Mr
            | CrochetToken::Mc
            | CrochetToken::Magic
            | CrochetToken::Ring
            | CrochetToken::Circle
            | CrochetToken::Inc
            | CrochetToken::Increase
            | CrochetToken::Dec
            | CrochetToken::Decrease
            | CrochetToken::Tog
            | CrochetToken::Together => Some((span, CodeMirrorClass::Keyword)),
            CrochetToken::Unknown => Some((span, CodeMirrorClass::Unknown)),
            _ => None,
        })
        .map(|(span, class)| {
            let (from, to) = mapper.to_utf16_span(span.start, span.end);

            CodeMirrorToken {
                from,
                to,
                class_name: class,
            }
        })
        .collect::<Vec<_>>();

    let parse_result = parse_tokens(input, tokens);

    let diagnostics = parse_result
        .errors
        .iter()
        .map(|error| {
            let (from, to) = mapper.to_utf16_span(error.span.start, error.span.end);

            CodeMirrorDiagnostic {
                from,
                to,
                severity: Severity::Error,
                message: format!(
                    "Expected: {}",
                    error
                        .expected
                        .iter()
                        .map(CrochetToken::as_diagnostic_str)
                        .join(", ")
                ),
            }
        })
        .collect();

    Ok(CodeMirrorParseResult {
        tokens: code_mirror_tokens,
        diagnostics,
    }
    .into_ts()?)
}

struct Utf16Mapper {
    // Maps each UTF-8 byte index to its corresponding UTF-16 code unit index
    byte_to_utf16: Vec<usize>,
}

impl Utf16Mapper {
    fn new(text: &str) -> Self {
        let mut byte_to_utf16 = vec![0; text.len() + 1];
        let mut utf16_offset = 0;

        for (byte_idx, ch) in text.char_indices() {
            byte_to_utf16[byte_idx] = utf16_offset;
            utf16_offset += ch.len_utf16();
        }
        // Store the final length for spans ending at EOF
        byte_to_utf16[text.len()] = utf16_offset;

        Self { byte_to_utf16 }
    }

    fn to_utf16_span(&self, start: usize, end: usize) -> (usize, usize) {
        (self.byte_to_utf16[start], self.byte_to_utf16[end])
    }
}
