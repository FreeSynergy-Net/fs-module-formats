//! Who is who: the identity of a package and the conflict of two packages over one type.
//!
//! Pattern: Value Object - a checked name and a plain record; the directory, not the finder, decides a conflict.

use fs_core_value::MediaType;

use crate::Presence;

/// The longest package identity, in bytes.
pub const PACKAGE_ID_MAX: usize = 128;

/// The identity of a package, as the host names it: the same package is the same identity. The handle the host gave in
/// `Source` is the handle `Finding::conflicts` hands back, so the person can be told WHICH packages conflict.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageId(String);

impl PackageId {
    /// A package identity: not empty, at most [`PACKAGE_ID_MAX`] bytes, no control character and no character that hides or joins invisibly
    /// text (bidirectional controls, zero-width and other invisible characters: `fs_core_format::is_hidden`), because the
    /// identities of a conflict are shown to a person. `None` otherwise.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let ok = !text.is_empty()
            && text.len() <= PACKAGE_ID_MAX
            && !text.chars().any(|c| {
                c.is_control() || fs_core_format::is_hidden(c) || is_joiner_or_selector(c)
            });
        ok.then(|| Self(text.to_owned()))
    }

    /// The identity as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Characters that are fine in prose but let two identities look alike: the zero-width joiners (U+200C, U+200D), the
/// variation selectors (U+FE00 to U+FE0F) and the Mongolian free variation selectors (U+180B to U+180D).
const fn is_joiner_or_selector(c: char) -> bool {
    matches!(c, '\u{200C}' | '\u{200D}' | '\u{FE00}'..='\u{FE0F}' | '\u{180B}'..='\u{180D}')
}

/// One package involved in a conflict.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Party {
    /// The package.
    pub package: PackageId,
    /// Whether it is installed or a catalog copy.
    pub presence: Presence,
}

/// Several DIFFERENT packages declare one media type.
///
/// A package that declares a well-known type (the type of a common format) removes that type's answer for everyone: every
/// party is left out of the candidates, EXCEPT that a single installed package keeps its candidate against catalog copies
/// of other packages (`installed_kept`). The host must tell the person which packages conflict (`parties`); the directory,
/// never the finder, decides who owns the type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    /// The type they all declare.
    pub media_type: MediaType,
    /// The packages, sorted, each once with its presence.
    pub parties: Vec<Party>,
    /// One installed package kept its candidate; only catalog copies were left out.
    pub installed_kept: bool,
}
