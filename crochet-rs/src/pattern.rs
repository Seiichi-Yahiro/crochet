mod instruction;
mod stitch;

pub use instruction::*;
pub use stitch::*;

#[derive(Debug, Clone)]
pub struct Pattern {
    initial: PatternStartInstruction,
    rows: Vec<PatternRow>,
}

impl Pattern {
    pub fn new(initial: PatternStartInstruction) -> Pattern {
        Self {
            initial,
            rows: Vec::new(),
        }
    }

    pub fn initial(&self) -> &PatternStartInstruction {
        &self.initial
    }

    pub fn rows(&self) -> &[PatternRow] {
        &self.rows
    }

    pub fn add_row<T: Into<PatternRow>>(&mut self, row: T) {
        self.rows.push(row.into());
    }
}

#[derive(Debug, Clone)]
pub struct PatternRow {
    instructions: Vec<Instruction>,
}

impl PatternRow {
    pub fn new(instructions: Vec<Instruction>) -> PatternRow {
        Self { instructions }
    }

    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }
}

impl From<Vec<Instruction>> for PatternRow {
    fn from(instructions: Vec<Instruction>) -> PatternRow {
        PatternRow { instructions }
    }
}
