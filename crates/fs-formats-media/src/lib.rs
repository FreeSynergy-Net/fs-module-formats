//! The media finder of the object host: the host's `MediaFinder` port over the ONE sniffer of the formats (`fs-formats-finding`). The
//! adapter holds the declarations of the installed formats, owned; the host asks it with the head of the stored bytes. It answers a media
//! type only when the bytes prove exactly one, from a declaration of an installed and verified package, and no weaker word (a name, a
//! claim) is ever passed in: what it cannot prove is no answer, and the host then stores `application/octet-stream`.
//!
//! Pattern: Adapter (a port of the host over a pure function); the declarations come from the composition root, this crate holds no list.

mod finder;

pub use finder::{Declared, FindingMedia};
