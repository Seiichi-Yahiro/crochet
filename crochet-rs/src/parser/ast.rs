use crate::parser::tokens::{
    CrochetToken, DecreaseInstruction, IncreaseInstruction, Instruction, InstructionGroup,
    IntegerLiteral, List, MagicRingInstruction, Parenthesized, Pattern, PatternRow, RepeatPrefix,
    RepeatSuffix, Root, StitchInstruction, StitchIntoInstruction, StitchLiteral,
    StitchTogetherInstruction,
};
use ast_node::AstNode;
use cstree::syntax::ResolvedNode;
use std::num::ParseIntError;

impl Root {
    fn pattern(&self) -> Option<Pattern> {
        self.node().children().find_map(Pattern::cast)
    }
}

impl Pattern {
    fn rows(&self) -> impl Iterator<Item = PatternRow> {
        self.node().children().filter_map(PatternRow::cast)
    }
}

impl PatternRow {
    fn instructions(&self) -> Vec<Instruction> {
        self.node()
            .children()
            .find_map(List::cast)
            .map_or(Vec::new(), |list| list.items::<Instruction>().collect())
    }
}

impl InstructionGroup {
    fn repetitions(
        &self,
    ) -> (
        Option<Result<u32, ParseIntError>>,
        Option<Result<u32, ParseIntError>>,
    ) {
        let prefix = RepeatPrefix::find_self(self.node()).and_then(|it| it.amount());
        let suffix = RepeatSuffix::find_self(self.node()).and_then(|it| it.amount());
        (prefix, suffix)
    }

    fn instructions(&self) -> Vec<Instruction> {
        self.node()
            .children()
            .find_map(Parenthesized::cast)
            .and_then(|p| p.content::<List>())
            .map(|list| list.items().collect::<Vec<Instruction>>())
            .unwrap_or_else(Vec::new)
    }
}

impl MagicRingInstruction {
    fn repetitions(&self) -> Option<Result<u32, ParseIntError>> {
        RepeatPrefix::find_self(self.node())?.amount()
    }

    fn stitch_kind(&self) -> Option<StitchKind> {
        StitchLiteral::find_self(self.node())?.stitch_kind()
    }

    fn instructions(&self) -> Option<Vec<Instruction>> {
        self.node()
            .children()
            .find_map(Parenthesized::cast)
            .and_then(|p| p.content::<List>())
            .map(|list| list.items().collect::<Vec<Instruction>>())
    }
}

impl IncreaseInstruction {
    fn repetitions(&self) -> Option<Result<u32, ParseIntError>> {
        RepeatPrefix::find_self(self.node())?.amount()
    }

    fn stitch_kind(&self) -> Option<StitchKind> {
        StitchLiteral::find_self(self.node())?.stitch_kind()
    }
}

impl StitchIntoInstruction {
    fn repetitions(&self) -> Option<Result<u32, ParseIntError>> {
        RepeatPrefix::find_self(self.node())?.amount()
    }

    fn stitch_kind(&self) -> Option<StitchKind> {
        StitchLiteral::find_self(self.node())?.stitch_kind()
    }

    fn instructions(&self) -> Option<Vec<Instruction>> {
        self.node()
            .children()
            .find_map(Parenthesized::cast)
            .and_then(|p| p.content::<List>())
            .map(|list| list.items().collect::<Vec<Instruction>>())
    }
}

impl DecreaseInstruction {
    fn repetitions(&self) -> Option<Result<u32, ParseIntError>> {
        RepeatPrefix::find_self(self.node())?.amount()
    }

    fn stitch_kind(&self) -> Option<StitchKind> {
        StitchLiteral::find_self(self.node())?.stitch_kind()
    }

    fn stitch_together_amount(&self) -> Option<Result<u32, ParseIntError>> {
        IntegerLiteral::find_self(self.node())?.value()
    }
}

impl StitchTogetherInstruction {
    fn repetitions(&self) -> Option<Result<u32, ParseIntError>> {
        RepeatPrefix::find_self(self.node())?.amount()
    }

    fn stitch_kind(&self) -> Option<StitchKind> {
        StitchLiteral::find_self(self.node())?.stitch_kind()
    }

    fn stitch_together_amount(&self) -> Option<Result<u32, ParseIntError>> {
        IntegerLiteral::find_self(self.node())?.value()
    }
}

impl StitchInstruction {
    fn repetitions(&self) -> Option<Result<u32, ParseIntError>> {
        RepeatPrefix::find_self(self.node())?.amount()
    }

    fn stitch_kind(&self) -> Option<StitchKind> {
        StitchLiteral::find_self(self.node())?.stitch_kind()
    }
}

impl StitchLiteral {
    fn stitch_kind(&self) -> Option<StitchKind> {
        self.node()
            .children_with_tokens()
            .filter_map(|it| it.into_token())
            .find_map(|token| StitchKind::try_from(token.kind()).ok())
    }

    fn find_self(node: &ResolvedNode<CrochetToken>) -> Option<Self> {
        node.children().find_map(Self::cast)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StitchKind {
    Skip,
    Chain,
    SlipStitch,
    SingleCrochet,
    HalfDoubleCrochet,
    DoubleCrochet,
    TrebleCrochet,
    DoubleTrebleCrochet,
}

impl TryFrom<CrochetToken> for StitchKind {
    type Error = ();

    fn try_from(token: CrochetToken) -> Result<Self, Self::Error> {
        match token {
            CrochetToken::Sk => Ok(Self::Skip),
            CrochetToken::Ch => Ok(Self::Chain),
            CrochetToken::SlSt | CrochetToken::Sl | CrochetToken::Ss => Ok(Self::SlipStitch),
            CrochetToken::Sc => Ok(Self::SingleCrochet),
            CrochetToken::Hdc => Ok(Self::HalfDoubleCrochet),
            CrochetToken::Dc => Ok(Self::DoubleCrochet),
            CrochetToken::Tr => Ok(Self::TrebleCrochet),
            CrochetToken::Dtr => Ok(Self::DoubleTrebleCrochet),
            _ => Err(()),
        }
    }
}

impl IntegerLiteral {
    fn value(&self) -> Option<Result<u32, ParseIntError>> {
        self.node()
            .children_with_tokens()
            .filter_map(|it| it.into_token())
            .find(|it| it.kind() == CrochetToken::Integer)
            .map(|token| token.text().parse::<u32>())
    }

    fn find_self(node: &ResolvedNode<CrochetToken>) -> Option<Self> {
        node.children().find_map(Self::cast)
    }
}

impl RepeatPrefix {
    fn amount(&self) -> Option<Result<u32, ParseIntError>> {
        IntegerLiteral::find_self(self.node())?.value()
    }

    fn find_self(node: &ResolvedNode<CrochetToken>) -> Option<Self> {
        node.children().find_map(Self::cast)
    }
}

impl RepeatSuffix {
    fn amount(&self) -> Option<Result<u32, ParseIntError>> {
        IntegerLiteral::find_self(self.node())?.value()
    }

    fn find_self(node: &ResolvedNode<CrochetToken>) -> Option<Self> {
        node.children().find_map(Self::cast)
    }
}

impl List {
    fn items<T: AstNode<CrochetToken>>(&self) -> impl Iterator<Item = T> {
        self.node().children().filter_map(T::cast)
    }
}

impl Parenthesized {
    fn content<T: AstNode<CrochetToken>>(&self) -> Option<T> {
        self.node().children().find_map(T::cast)
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::ast::StitchKind;
    use crate::parser::cst::Parser;
    use crate::parser::tokens::{Decrease, Increase, Instruction, Root};
    use ast_node::AstNode;
    use pretty_assertions::assert_eq;
    use std::assert_matches;

    fn parse_first_instruction(input: &str) -> Instruction {
        let mut parser = Parser::new(input);
        parser.parse();
        let result = parser.finish();

        let root = Root::cast(&result.root).unwrap();
        let instructions = root
            .pattern()
            .unwrap()
            .rows()
            .next()
            .unwrap()
            .instructions();

        instructions[0].clone()
    }

    #[test]
    fn full_stitch_instruction() {
        let instruction = parse_first_instruction("2 * sk");

        let Instruction::StitchInstruction(instruction) = instruction else {
            assert_matches!(instruction, Instruction::StitchInstruction(_));
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(2)));
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::Skip));
    }

    #[test]
    fn partial_stitch_instruction() {
        let instruction = parse_first_instruction("ch");

        let Instruction::StitchInstruction(instruction) = instruction else {
            assert_matches!(instruction, Instruction::StitchInstruction(_));
            return;
        };

        assert_eq!(instruction.repetitions(), None);
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::Chain));
    }

    #[test]
    fn full_decrease_instruction() {
        let instruction = parse_first_instruction("2 * sc-dec over next 3 sts");

        let Instruction::Decrease(Decrease::DecreaseInstruction(instruction)) = instruction else {
            assert_matches!(
                instruction,
                Instruction::Decrease(Decrease::DecreaseInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(2)));
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::SingleCrochet));
        assert_eq!(instruction.stitch_together_amount(), Some(Ok(3)));
    }

    #[test]
    fn partial_decrease_instruction() {
        let instruction = parse_first_instruction("dec");

        let Instruction::Decrease(Decrease::DecreaseInstruction(instruction)) = instruction else {
            assert_matches!(
                instruction,
                Instruction::Decrease(Decrease::DecreaseInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), None);
        assert_eq!(instruction.stitch_kind(), None);
        assert_eq!(instruction.stitch_together_amount(), None);
    }

    #[test]
    fn full_stitch_together_instruction() {
        let instruction = parse_first_instruction("2 * hdc 3 together");

        let Instruction::Decrease(Decrease::StitchTogetherInstruction(instruction)) = instruction
        else {
            assert_matches!(
                instruction,
                Instruction::Decrease(Decrease::StitchTogetherInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(2)));
        assert_eq!(
            instruction.stitch_kind(),
            Some(StitchKind::HalfDoubleCrochet)
        );
        assert_eq!(instruction.stitch_together_amount(), Some(Ok(3)));
    }

    #[test]
    fn partial_stitch_together_instruction() {
        let instruction = parse_first_instruction("dc 3 together");

        let Instruction::Decrease(Decrease::StitchTogetherInstruction(instruction)) = instruction
        else {
            assert_matches!(
                instruction,
                Instruction::Decrease(Decrease::StitchTogetherInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), None);
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::DoubleCrochet));
        assert_eq!(instruction.stitch_together_amount(), Some(Ok(3)));
    }

    #[test]
    fn full_increase_instruction() {
        let instruction = parse_first_instruction("2 * sc-inc");

        let Instruction::Increase(Increase::IncreaseInstruction(instruction)) = instruction else {
            assert_matches!(
                instruction,
                Instruction::Increase(Increase::IncreaseInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(2)));
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::SingleCrochet));
    }

    #[test]
    fn partial_increase_instruction() {
        let instruction = parse_first_instruction("inc");

        let Instruction::Increase(Increase::IncreaseInstruction(instruction)) = instruction else {
            assert_matches!(
                instruction,
                Instruction::Increase(Increase::IncreaseInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), None);
        assert_eq!(instruction.stitch_kind(), None);
    }

    #[test]
    fn full_stitch_into_instruction() {
        let instruction = parse_first_instruction("2 * sc into next st");

        let Instruction::Increase(Increase::StitchIntoInstruction(instruction)) = instruction
        else {
            assert_matches!(
                instruction,
                Instruction::Increase(Increase::StitchIntoInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(2)));
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::SingleCrochet));
        assert_eq!(instruction.instructions(), None);
    }

    #[test]
    fn partial_stitch_into_instruction() {
        let instruction = parse_first_instruction("tr into next st");

        let Instruction::Increase(Increase::StitchIntoInstruction(instruction)) = instruction
        else {
            assert_matches!(
                instruction,
                Instruction::Increase(Increase::StitchIntoInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), None);
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::TrebleCrochet));
        assert_eq!(instruction.instructions(), None);
    }

    #[test]
    fn group_into_instruction() {
        let instruction = parse_first_instruction("2 * (sc, (hdc, dc)) into next st");

        let Instruction::Increase(Increase::StitchIntoInstruction(instruction)) = instruction
        else {
            assert_matches!(
                instruction,
                Instruction::Increase(Increase::StitchIntoInstruction(_))
            );
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(2)));
        assert_eq!(instruction.stitch_kind(), None);
        assert_matches!(
            instruction.instructions(),
            Some([
                Instruction::StitchInstruction(_),
                Instruction::InstructionGroup(_)
            ])
        );
    }

    #[test]
    fn full_magic_ring_instruction() {
        let instruction = parse_first_instruction("6 * sc into a magic ring");

        let Instruction::MagicRingInstruction(instruction) = instruction else {
            assert_matches!(instruction, Instruction::MagicRingInstruction(_));
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(6)));
        assert_eq!(instruction.stitch_kind(), Some(StitchKind::SingleCrochet));
        assert_eq!(instruction.instructions(), None);
    }

    #[test]
    fn partial_magic_ring_instruction() {
        let instruction = parse_first_instruction("dtr in a mr");

        let Instruction::MagicRingInstruction(instruction) = instruction else {
            assert_matches!(instruction, Instruction::MagicRingInstruction(_));
            return;
        };

        assert_eq!(instruction.repetitions(), None);
        assert_eq!(
            instruction.stitch_kind(),
            Some(StitchKind::DoubleTrebleCrochet)
        );
        assert_eq!(instruction.instructions(), None);
    }

    #[test]
    fn group_into_magic_ring_instruction() {
        let instruction = parse_first_instruction("2 * (sc, (hdc, dc)) into magic circle");

        let Instruction::MagicRingInstruction(instruction) = instruction else {
            assert_matches!(instruction, Instruction::MagicRingInstruction(_));
            return;
        };

        assert_eq!(instruction.repetitions(), Some(Ok(2)));
        assert_eq!(instruction.stitch_kind(), None);
        assert_matches!(
            instruction.instructions(),
            Some([
                Instruction::StitchInstruction(_),
                Instruction::InstructionGroup(_)
            ])
        );
    }

    #[test]
    fn group_with_prefix_instruction() {
        let instruction = parse_first_instruction("2 * (sc, (hdc, dc))");

        let Instruction::InstructionGroup(instruction) = instruction else {
            assert_matches!(instruction, Instruction::InstructionGroup(_));
            return;
        };

        assert_eq!(instruction.repetitions(), (Some(Ok(2)), None));
        assert_matches!(
            instruction.instructions(),
            [
                Instruction::StitchInstruction(_),
                Instruction::InstructionGroup(_)
            ]
        );
    }

    #[test]
    fn group_with_suffix_instruction() {
        let instruction = parse_first_instruction("(sc, (hdc, dc)) * 2");

        let Instruction::InstructionGroup(instruction) = instruction else {
            assert_matches!(instruction, Instruction::InstructionGroup(_));
            return;
        };

        assert_eq!(instruction.repetitions(), (None, Some(Ok(2))));
        assert_matches!(
            instruction.instructions(),
            [
                Instruction::StitchInstruction(_),
                Instruction::InstructionGroup(_)
            ]
        );
    }
}
