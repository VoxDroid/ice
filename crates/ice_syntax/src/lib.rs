//! From source text to a syntax tree.

mod dump;
mod expressions;
mod interpolate;
mod items;
mod lexer;
mod parser;
mod patterns;
mod statements;
mod token;
mod tree;
mod types;

pub use dump::dump;
pub use lexer::{lex, text_value};
pub use parser::parse;
pub use token::{Token, TokenKind};
pub use tree::{
    Expression, FunctionKind, Item, LetValue, List, Mode, Node, NodeId, Pattern, Statement, Tree,
    Type,
};
