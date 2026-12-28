//! How an answer is known: the evidence, and the candidate that carries it.
//!
//! Pattern: Value Object - closed words (`Evidence` has exactly the three sources there are, so it is an enum) and the plain
//! candidate. The order of the evidence is read in ONE place, `Finding::counting`.

use fs_core_value::MediaType;

/// Where an answer comes from, weakest first (the derived order is the order of strength).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Evidence {
    /// The way the thing arrived said so (a declared type such as a Content-Type). Nothing was checked.
    Claim,
    /// The ending of the name.
    Name,
    /// The bytes of the head matched a declared rule of a VERIFIED declaration.
    Content,
}

/// Whether the declaring package is verified (signed and checked by the host). The host decides; this crate only believes
/// the word it is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trust {
    /// Checked: its rules may give `Content` evidence.
    Verified,
    /// Not checked: its ending may give `Name` evidence at most, its magic is never read.
    Unverified,
}

/// Whether the declaring package is installed here or only known from a copy in the catalog (the "after loading" case).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Presence {
    /// Installed: the format can be handled now.
    Installed,
    /// Only a catalog copy: it may be offered to the person, never opened on.
    CatalogCopy,
}

/// Which declared rule matched. The type is the type of the DECLARING format; no text of the input is in here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRef {
    /// The media type of the declaring format.
    pub format: MediaType,
    /// For `Content` the index in the format's magic rules, for `Name` the index in its endings.
    pub index: usize,
    /// Whether that package is installed.
    pub presence: Presence,
    /// Whether that package is verified. Only a verified, installed package gives an automatic match.
    pub trust: Trust,
}

/// One answer: a type, how it is known and which rule said so.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Candidate {
    /// The type the directory answers by.
    pub media_type: MediaType,
    /// How it is known.
    pub evidence: Evidence,
    /// The rule that matched; `None` for a `Claim` (nothing matched, it was only said).
    pub rule: Option<RuleRef>,
}

impl Candidate {
    /// Whether the open decision may open on this candidate without asking: the evidence is a name or bytes (never only a
    /// claim) and the declaring package is INSTALLED and VERIFIED (an unverified package never gets an automatic match). A candidate from a catalog copy is never an automatic one; whether it
    /// is the only one is for the open decision to check (see `Finding::needs_person`).
    #[must_use]
    pub fn is_installed_match(&self) -> bool {
        self.evidence > Evidence::Claim
            && self.rule.as_ref().is_some_and(|rule| {
                rule.presence == Presence::Installed && rule.trust == Trust::Verified
            })
    }
}
