use crate::parser::StitchKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternStartInstruction {
    MagicRing(MagicRing),
    Chain(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Stitch(Stitch),
    Increase(Increase),
    Decrease(Decrease),
    Group(Group),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MagicRing {
    pub stitches: Vec<Stitch>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stitch {
    pub executions: u32,
    pub kind: StitchKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Increase {
    pub executions: u32,
    pub stitches: Vec<Stitch>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decrease {
    pub executions: u32,
    pub kind: StitchKind,
    pub stitch_together_amount: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub executions: u32,
    pub instructions: Vec<Instruction>,
}

impl MagicRing {
    pub fn new(stitches: Vec<Stitch>) -> Self {
        Self { stitches }
    }
}

impl Stitch {
    pub fn new(executions: u32, kind: StitchKind) -> Self {
        Self { executions, kind }
    }

    pub fn iter(&self) -> std::iter::RepeatN<StitchKind> {
        std::iter::repeat_n(self.kind, self.executions as usize)
    }
}

impl IntoIterator for Stitch {
    type Item = StitchKind;
    type IntoIter = std::iter::RepeatN<StitchKind>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::repeat_n(self.kind, self.executions as usize)
    }
}

impl IntoIterator for &Stitch {
    type Item = StitchKind;
    type IntoIter = std::iter::RepeatN<StitchKind>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Default for Increase {
    fn default() -> Self {
        Self {
            executions: 1,
            stitches: vec![Stitch {
                executions: 1,
                kind: StitchKind::SingleCrochet,
            }],
        }
    }
}

impl Default for Decrease {
    fn default() -> Self {
        Self {
            executions: 1,
            kind: StitchKind::SingleCrochet,
            stitch_together_amount: 2,
        }
    }
}

impl From<Stitch> for Instruction {
    fn from(stitch: Stitch) -> Self {
        Self::Stitch(stitch)
    }
}

impl From<Increase> for Instruction {
    fn from(stitch: Increase) -> Self {
        Self::Increase(stitch)
    }
}

impl From<Decrease> for Instruction {
    fn from(stitch: Decrease) -> Self {
        Self::Decrease(stitch)
    }
}

impl From<Group> for Instruction {
    fn from(stitch: Group) -> Self {
        Self::Group(stitch)
    }
}
