use crate::pattern::stitch::Stitch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    MagicRing(u32),
    Stitch(Stitch, u32),
    Increase(Stitch, u32),
    Decrease(Stitch, u32),
}
