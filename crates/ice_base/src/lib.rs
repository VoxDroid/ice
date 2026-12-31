//! What every part of the Ice compiler shares: source files, places in them, and names.

mod code;
mod diagnostic;
mod file;
mod name;
mod render;
mod span;

pub use code::{Code, Level};
pub use diagnostic::{Diagnostic, Label, Sink};
pub use file::{File, FileError, FileId, FileTable, MAX_FILE_SIZE, Position};
pub use name::{Interner, Name};
pub use render::{Format, render};
pub use span::Span;
