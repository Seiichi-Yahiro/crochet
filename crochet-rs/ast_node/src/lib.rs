use cstree::Syntax;
use cstree::syntax::ResolvedNode;

pub use ast_node_proc_macro::GenerateAst;

pub trait AstNode<T: Syntax>: Sized {
    fn can_cast(token: T) -> bool;
    fn cast(node: &ResolvedNode<T>) -> Option<Self>;
    fn node(&self) -> &ResolvedNode<T>;
}
