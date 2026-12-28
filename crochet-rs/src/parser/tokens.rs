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
    pub fn is_trivia(self) -> bool {
        match self {
            CrochetToken::Whitespace => true,
            _ => false,
        }
    }
}
