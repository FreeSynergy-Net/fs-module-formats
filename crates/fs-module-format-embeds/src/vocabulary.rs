//! What the host can show: the words of the reader, as data of the host.
//!
//! Pattern: Strategy (the host decides; the reader asks) with one ready list, `KnownKinds`.

use std::collections::BTreeSet;

use fs_core_command::Target;
use fs_core_value::KindName;

/// Which targets the host can render in place.
pub trait Vocabulary {
    /// Whether the host can show `target`.
    fn knows(&self, target: &Target) -> bool;
}

/// The kinds of object a host can show; it knows an object target of one of them, and nothing else (no program, no word, no
/// workflow).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownKinds {
    kinds: BTreeSet<KindName>,
}

impl KnownKinds {
    /// The kinds the host shows.
    #[must_use]
    pub fn new(kinds: impl IntoIterator<Item = KindName>) -> Self {
        Self {
            kinds: kinds.into_iter().collect(),
        }
    }
}

impl Vocabulary for KnownKinds {
    fn knows(&self, target: &Target) -> bool {
        matches!(target, Target::Object { kind, .. } if self.kinds.contains(kind))
    }
}
