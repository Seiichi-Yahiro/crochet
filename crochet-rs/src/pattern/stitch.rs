use std::fmt::Display;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Stitch {
    Chain,
    SlipStitch,
    SingleCrochet,
    HalfDoubleCrochet,
    DoubleCrochet,
    TrebleCrochet,
}

const YARN_SIZE: f32 = 2.0 / 1000.0;
const NEEDLE_SIZE: f32 = 4.0 / 1000.0;

impl Stitch {
    pub fn height(&self) -> f32 {
        match self {
            Stitch::Chain => 0.0,
            Stitch::SlipStitch => YARN_SIZE,
            Stitch::SingleCrochet => YARN_SIZE * 2.0,
            Stitch::HalfDoubleCrochet => YARN_SIZE * 3.0,
            Stitch::DoubleCrochet => YARN_SIZE * 4.0,
            Stitch::TrebleCrochet => YARN_SIZE * 6.0,
        }
    }

    pub fn length(&self) -> f32 {
        NEEDLE_SIZE + 2.0 * YARN_SIZE
    }
}

impl Display for Stitch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Stitch::Chain => "ch",
            Stitch::SlipStitch => "sl",
            Stitch::SingleCrochet => "sc",
            Stitch::HalfDoubleCrochet => "hdc",
            Stitch::DoubleCrochet => "dc",
            Stitch::TrebleCrochet => "tr",
        };

        write!(f, "{:?}", value)
    }
}
