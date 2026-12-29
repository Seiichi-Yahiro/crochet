use ast_node::GenerateAst;
use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, cstree::Syntax, GenerateAst)]
#[ast_enum(Instruction = [Increase, Decrease])]
#[repr(u32)]
pub enum CrochetToken {
    // Keywords
    Sk,
    Ch,
    Ss,
    Sl,
    SlSt,
    Sc,
    Hdc,
    Dc,
    Tr,
    Dtr,
    Mr,
    Mc,
    Magic,
    Ring,
    Circle,
    A,
    Inc,
    Increase,
    Dec,
    Decrease,
    Tog,
    Together,
    Over,
    Next,
    Stitches,
    Stitch,
    Sts,
    St,
    Into,
    In,

    // Symbols
    Comma,
    Hyphen,
    Star,
    LeftParen,
    RightParen,

    // Other
    Integer,
    Whitespace,
    Newline,
    EOF,
    Unknown,
    Error,

    // Nodes
    #[ast_node]
    Root,

    #[ast_node]
    Pattern,
    #[ast_node]
    PatternRow,

    #[ast_node(enum = Instruction)]
    InstructionGroup,

    #[ast_node]
    List,
    #[ast_node]
    Parenthesized,

    #[ast_node]
    StitchLiteral,
    #[ast_node]
    IntegerLiteral,

    #[ast_node]
    RepeatPrefix,
    #[ast_node]
    RepeatSuffix,

    #[ast_node(enum = Instruction)]
    StitchInstruction,

    #[ast_node(enum = Increase)]
    IncreaseInstruction,
    #[ast_node(enum = Increase)]
    StitchIntoInstruction,

    #[ast_node(enum = Decrease)]
    DecreaseInstruction,
    #[ast_node(enum = Decrease)]
    StitchTogetherInstruction,

    #[ast_node(enum = Instruction)]
    MagicRingInstruction,
}

impl Display for CrochetToken {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        let value = match self {
            CrochetToken::Sk => "sk",
            CrochetToken::Ch => "ch",
            CrochetToken::Ss => "ss",
            CrochetToken::Sl => "sl",
            CrochetToken::SlSt => "slst",
            CrochetToken::Sc => "sc",
            CrochetToken::Hdc => "hdc",
            CrochetToken::Dc => "dc",
            CrochetToken::Tr => "tr",
            CrochetToken::Dtr => "dtr",
            CrochetToken::Mr => "mr",
            CrochetToken::Mc => "mc",
            CrochetToken::Magic => "magic",
            CrochetToken::Ring => "ring",
            CrochetToken::Circle => "circle",
            CrochetToken::A => "a",
            CrochetToken::Inc => "inc",
            CrochetToken::Increase => "increase",
            CrochetToken::Dec => "dec",
            CrochetToken::Decrease => "decrease",
            CrochetToken::Tog => "tog",
            CrochetToken::Together => "together",
            CrochetToken::Over => "over",
            CrochetToken::Next => "next",
            CrochetToken::Stitches => "stitches",
            CrochetToken::Stitch => "stitch",
            CrochetToken::Sts => "sts",
            CrochetToken::St => "st",
            CrochetToken::Into => "into",
            CrochetToken::In => "in",
            CrochetToken::Comma => ",",
            CrochetToken::Hyphen => "-",
            CrochetToken::Star => "*",
            CrochetToken::LeftParen => "(",
            CrochetToken::RightParen => ")",
            CrochetToken::Integer => "integer",
            CrochetToken::Newline => "newline",
            CrochetToken::Unknown => "unknown",
            CrochetToken::Error => "error",
            CrochetToken::EOF => "EOF",
            otherwise => &format!("{:?}", otherwise),
        };

        write!(f, "{}", value)
    }
}
