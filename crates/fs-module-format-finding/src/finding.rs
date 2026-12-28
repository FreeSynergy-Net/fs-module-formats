//! The Finding: everything found out about one thing, as a plain value.
//!
//! Pattern: Value Object - made only by `find`, read by the open decision. It holds no bytes of the head and no raw name,
//! so no output of it can carry what an attacker wrote.

use crate::{Candidate, Conflict, Evidence};

/// What was found out about one thing from a bounded head, a name and a claim.
///
/// The Finding decides nothing. The open decision reads it, and it must obey these rules:
///
/// 1. **Do not open silently, ask the person** whenever [`Finding::needs_person`] is true. That is: [`Finding::disagrees`]
///    (a weaker answer names another type than the counting one), [`Finding::ambiguous`] (two or more answers of the same
///    strongest evidence, e.g. a polyglot whose bytes match two formats), [`Finding::more`] (the list was cut) or
///    [`Finding::conflicts`] (different packages declared one type and no single installed package was kept). Never an automatic pick, never "the most special wins".
/// 2. When `more` is true the open decision must NOT choose by itself: the candidates shown are only the first of a fixed
///    order, the real answer may be among those left out. It asks the person.
/// 3. Only a candidate with [`Candidate::is_installed_match`] can be opened now; a catalog copy is offered, never opened.
///
/// An empty list means unknown (never a candidate named unknown).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub(crate) candidates: Vec<Candidate>,
    pub(crate) more: bool,
    pub(crate) cut: bool,
    pub(crate) head_len: usize,
    pub(crate) name_shown: String,
    pub(crate) conflicts: Vec<Conflict>,
    pub(crate) comparisons: usize,
}

impl Finding {
    /// Every candidate kept, strongest evidence first, then by media type name: the same on every run.
    #[must_use]
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    /// The strongest evidence present, or `None` for an empty finding.
    fn strongest(&self) -> Option<Evidence> {
        self.candidates.iter().map(|one| one.evidence).max()
    }

    /// The candidates that count: those of the strongest evidence (bytes beat name beat claim). The weaker words are never
    /// used for the lookup.
    pub fn counting(&self) -> impl Iterator<Item = &Candidate> {
        let strongest = self.strongest();
        self.candidates
            .iter()
            .filter(move |one| Some(one.evidence) == strongest)
    }

    /// Whether a weaker answer names another type than what counts (a claim says PDF, the bytes are a program). Said to the
    /// person; the weaker word is never used.
    #[must_use]
    pub fn disagrees(&self) -> bool {
        let strongest = self.strongest();
        self.candidates
            .iter()
            .filter(|one| Some(one.evidence) != strongest)
            .any(|weaker| {
                self.counting()
                    .all(|counted| counted.media_type != weaker.media_type)
            })
    }

    /// Whether two or more answers have the strongest evidence (ambiguous magic, a polyglot). The finder never picks one.
    #[must_use]
    pub fn ambiguous(&self) -> bool {
        self.counting().nth(1).is_some()
    }

    /// Whether the open decision must ask the person: [`Finding::disagrees`], [`Finding::ambiguous`], [`Finding::more`] or
    /// a conflict of declarations. It is never an automatic pick.
    #[must_use]
    pub fn needs_person(&self) -> bool {
        self.disagrees()
            || self.ambiguous()
            || self.more
            || self.conflicts.iter().any(|one| !one.installed_kept)
    }

    /// The candidate list was cut at `CANDIDATES_MAX`: more matched than are listed. The open decision must not choose by
    /// itself then.
    #[must_use]
    pub const fn more(&self) -> bool {
        self.more
    }

    /// The head was longer than `HEAD_MAX` and was cut before matching.
    #[must_use]
    pub const fn cut(&self) -> bool {
        self.cut
    }

    /// How many bytes of the head were looked at (at most `HEAD_MAX`).
    #[must_use]
    pub const fn head_len(&self) -> usize {
        self.head_len
    }

    /// The name for messages: one line, escaped, at most `LABEL_MAX` bytes; empty when no name was given. The raw name never
    /// leaves the crate.
    #[must_use]
    pub fn name_shown(&self) -> &str {
        &self.name_shown
    }

    /// Types that more than one DIFFERENT package declared, with the packages named (so the host can tell the person WHICH
    /// conflict). A package that declares a well-known type removes that type's `Content` answer for everyone: the finder
    /// refuses to pick, leaves every party out and the person is asked. The one exception: a single installed package keeps
    /// its candidate against catalog copies of other packages (`Conflict::installed_kept`). Two sources of the SAME package
    /// are no conflict; its installed source is preferred over its catalog copy.
    #[must_use]
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    /// How many bytes were compared in all: the measure of the bounded scan.
    #[must_use]
    pub const fn comparisons(&self) -> usize {
        self.comparisons
    }
}
