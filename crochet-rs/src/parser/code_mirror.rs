use crate::parser::lexer::lex;
use crate::parser::tokens::CrochetToken;
use serde::Serialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::wasm_bindgen;

#[derive(Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CodeMirrorClass {
    Number,
    Stitch,
    Keyword,
    Error,
}

#[derive(Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeMirrorToken {
    start: usize,
    end: usize,
    class_name: CodeMirrorClass,
}

impl CodeMirrorToken {
    fn map_to_utf16(&mut self, mapper: &Utf16Mapper) {
        let (start, end) = mapper.to_utf16_span(self.start, self.end);
        self.start = start;
        self.end = end;
    }
}

#[wasm_bindgen]
pub fn code_mirror_tokenize(input: &str) -> Vec<Ts<CodeMirrorToken>> {
    let tokens = lex(input);
    let mapper = Utf16Mapper::new(input);

    tokens
        .into_iter()
        .filter_map(|(token, span)| match token {
            CrochetToken::Integer => Some(CodeMirrorToken {
                start: span.start,
                end: span.end,
                class_name: CodeMirrorClass::Number,
            }),
            CrochetToken::Sk
            | CrochetToken::Ch
            | CrochetToken::Ss
            | CrochetToken::Sl
            | CrochetToken::SlSt
            | CrochetToken::Sc
            | CrochetToken::Hdc
            | CrochetToken::Dc
            | CrochetToken::Tr
            | CrochetToken::Dtr => Some(CodeMirrorToken {
                start: span.start,
                end: span.end,
                class_name: CodeMirrorClass::Stitch,
            }),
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
            | CrochetToken::Together => Some(CodeMirrorToken {
                start: span.start,
                end: span.end,
                class_name: CodeMirrorClass::Keyword,
            }),
            CrochetToken::Unknown => Some(CodeMirrorToken {
                start: span.start,
                end: span.end,
                class_name: CodeMirrorClass::Error,
            }),
            _ => None,
        })
        .map(|mut token| {
            token.map_to_utf16(&mapper);
            token
        })
        .filter_map(|token| token.into_ts().ok())
        .collect()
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
