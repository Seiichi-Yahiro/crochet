use crate::pattern::instruction::Instruction;

pub mod instruction;
pub mod stitch;

#[derive(Debug, Clone)]
pub struct PatternRow {
    instructions: Vec<Instruction>,
}

impl PatternRow {
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }
}

impl From<Vec<Instruction>> for PatternRow {
    fn from(instructions: Vec<Instruction>) -> PatternRow {
        PatternRow { instructions }
    }
}

#[derive(Debug, Clone)]
pub struct Pattern {
    rows: Vec<PatternRow>,
}

impl Pattern {
    pub fn rows(&self) -> &[PatternRow] {
        &self.rows
    }
}

impl From<Vec<PatternRow>> for Pattern {
    fn from(rows: Vec<PatternRow>) -> Pattern {
        Pattern { rows }
    }
}
