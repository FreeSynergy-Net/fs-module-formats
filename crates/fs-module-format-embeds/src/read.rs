//! Reading the embeds of a text.
//!
//! Pattern: Adapter (the commands of a format, filtered to render mode and checked against the host's vocabulary).

use fs_core_command::{Command, Mode, Refusal, RefusalCode};
use fs_format_commonmark_links::commands;
use fs_format_html::elements;

use crate::error::ReadError;
use crate::vocabulary::Vocabulary;

/// A command in render mode for a target the host knows: what a window takes to the object host to show the object in place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderRequest {
    command: Command,
}

impl RenderRequest {
    /// The command to send (mode `Render`).
    #[must_use]
    pub const fn command(&self) -> &Command {
        &self.command
    }

    /// The command, by value.
    #[must_use]
    pub fn into_command(self) -> Command {
        self.command
    }
}

/// One embed of a text, in reading order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Embed {
    /// The text of the link or the element: shown when the object cannot be, never part of the command. It is DOCUMENT text, written by
    /// whoever wrote the text: a window shows it as plain text only (never as markup, a link or a command) and never trusts it.
    pub label: String,
    /// What to show, or why not (the format's syntax refusal, or `word-unknown` for a target the vocabulary does not know). The `detail`
    /// of a refusal quotes the target text of the document: it goes to the person or the audit log only through the escaping `Display`
    /// path of the refusal, never raw into a window.
    pub request: Result<RenderRequest, Refusal>,
}

/// An embed of a command that parsed: skipped when it asks to act, refused when the host does not know the target.
fn embed_of(label: String, command: Command, vocabulary: &dyn Vocabulary) -> Option<Embed> {
    if command.mode() != Mode::Render {
        return None;
    }
    let request = if vocabulary.knows(command.target()) {
        Ok(RenderRequest { command })
    } else {
        Err(Refusal {
            code: RefusalCode::WordUnknown,
            detail: Some(command.target_text()),
        })
    };
    Some(Embed { label, request })
}

/// Every embed of a markdown text: each `![text](fs:...)`, in reading order. A link `[text](fs:...)` is an act and is skipped; an
/// ordinary link is no command. A bad `fs:` target stays in the result as a refused item.
///
/// # Errors
/// [`ReadError::Markdown`]: the text is too long or holds too many `fs:` links.
pub fn read_markdown(text: &str, vocabulary: &dyn Vocabulary) -> Result<Vec<Embed>, ReadError> {
    let mut out = Vec::new();
    for found in commands(text)? {
        match found.command {
            Ok(command) => out.extend(embed_of(found.label, command, vocabulary)),
            Err(error) => out.push(Embed {
                label: found.label,
                request: Err(error.refusal()),
            }),
        }
    }
    Ok(out)
}

/// Every embed of an html text: each `<fs-object>` in render mode (the default), in reading order. An element with `mode="act"`
/// is skipped. A bad element stays in the result as a refused item.
///
/// # Errors
/// [`ReadError::Html`]: the text is too long or holds too many elements.
pub fn read_html(text: &str, vocabulary: &dyn Vocabulary) -> Result<Vec<Embed>, ReadError> {
    let mut out = Vec::new();
    for found in elements(text)? {
        match found.command {
            Ok(command) => out.extend(embed_of(found.label, command, vocabulary)),
            Err(error) => out.push(Embed {
                label: found.label,
                request: Err(error.refusal()),
            }),
        }
    }
    Ok(out)
}
