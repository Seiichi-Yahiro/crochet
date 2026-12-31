use ast_node::GenerateAst;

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

impl CrochetToken {
    pub fn as_diagnostic_str(&self) -> &'static str {
        match self {
            Self::Sk => "'sk'",
            Self::Ch => "'ch'",
            Self::Ss => "'ss'",
            Self::Sl => "'sl'",
            Self::SlSt => "'slst'",
            Self::Sc => "'sc'",
            Self::Hdc => "'hdc'",
            Self::Dc => "'dc'",
            Self::Tr => "'tr'",
            Self::Dtr => "'dtr'",
            Self::Mr => "'mr'",
            Self::Mc => "'mc'",
            Self::Magic => "'magic'",
            Self::Ring => "'ring'",
            Self::Circle => "'circle'",
            Self::A => "'a'",
            Self::Inc => "'inc'",
            Self::Increase => "'increase'",
            Self::Dec => "'dec'",
            Self::Decrease => "'decrease'",
            Self::Tog => "'tog'",
            Self::Together => "'together'",
            Self::Over => "'over'",
            Self::Next => "'next'",
            Self::Stitches => "'stitches'",
            Self::Stitch => "'stitch'",
            Self::Sts => "'sts'",
            Self::St => "'st'",
            Self::Into => "'into'",
            Self::In => "'in'",
            Self::Comma => "','",
            Self::Hyphen => "'-'",
            Self::Star => "'*'",
            Self::LeftParen => "'('",
            Self::RightParen => "')'",
            Self::Integer => "<integer>",
            Self::Newline => "<newline>",
            Self::StitchLiteral => "<stitch>",
            _ => "",
        }
    }
}
