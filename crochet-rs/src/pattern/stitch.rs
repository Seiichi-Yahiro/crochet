pub use crate::parser::StitchKind;

const YARN_SIZE: f32 = 2.0 / 1000.0;
const NEEDLE_SIZE: f32 = 4.0 / 1000.0;

pub const STITCH_LENGTH: f32 = NEEDLE_SIZE + 2.0 * YARN_SIZE;

impl StitchKind {
    pub fn height(&self) -> f32 {
        match self {
            Self::Skip | Self::Chain => 0.0,
            Self::SlipStitch => YARN_SIZE,
            Self::SingleCrochet => YARN_SIZE * 2.0,
            Self::HalfDoubleCrochet => YARN_SIZE * 3.0,
            Self::DoubleCrochet => YARN_SIZE * 4.0,
            Self::TrebleCrochet => YARN_SIZE * 6.0,
            Self::DoubleTrebleCrochet => YARN_SIZE * 8.0,
        }
    }
}
