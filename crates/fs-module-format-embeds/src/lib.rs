//! The reader of embedded objects in a text.
//!
//! Pattern: Adapter (the two format crates to one list of render requests) + Strategy (the `Vocabulary` is the host's, so this
//! crate never names a kind such as a task).

mod error;
mod read;
mod vocabulary;

pub use error::ReadError;
pub use read::{Embed, RenderRequest, read_html, read_markdown};
pub use vocabulary::{KnownKinds, Vocabulary};
