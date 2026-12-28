//! Why a whole text could not be read.
//!
//! Pattern: Value Object (a closed list of faults; each carries the fault of its format).

use std::fmt;

use fs_format_commonmark_links::MarkdownError;
use fs_format_html::HtmlError;

/// The text as a whole is refused (too long, or too many embeds); one bad embed is not this, it is an item with a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadError {
    /// The markdown reader refused the text.
    Markdown(MarkdownError),
    /// The html reader refused the text.
    Html(HtmlError),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Markdown(error) => error.fmt(f),
            Self::Html(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ReadError {}

impl From<MarkdownError> for ReadError {
    fn from(error: MarkdownError) -> Self {
        Self::Markdown(error)
    }
}

impl From<HtmlError> for ReadError {
    fn from(error: HtmlError) -> Self {
        Self::Html(error)
    }
}
