//! The finder: declared rules, a bounded head, a name and a claim in; a Finding out.
//!
//! Pattern: Strategy-free pure function - one bounded walk over the declarations; no allocation proportional to the head, no
//! regex, no search of unbounded length.

use fs_core_format::{Ending, MagicRule, label_to_show};
use fs_core_value::MediaType;

use crate::settle::settle;
use crate::{Candidate, Evidence, Finding, RuleRef, Source, Trust};

/// The most bytes of the head that are looked at; a longer head is cut (never refused).
pub const HEAD_MAX: usize = 65_536;

/// The longest name the ending step reads (the file-name limit of the common file systems); a longer name is shown cut and
/// gives no `Name` evidence.
pub const NAME_MAX: usize = 255;

/// The most candidates kept; the rest are dropped in the fixed order and `Finding::more` says so.
pub const CANDIDATES_MAX: usize = 16;

/// Finds what the thing could be. Pure and total: the same arguments give an equal `Finding`, whatever the order of
/// `sources`, and it never panics.
///
/// The type of every candidate is the type of the declaring format. A type declared by two DIFFERENT packages is a conflict
/// of the directory: they are left out (a single installed package keeps its candidate against catalog copies) and named in
/// `Finding::conflicts`. A source whose magic is at fault
/// (`FormatSpec::magic_faults`) or that is unverified gives no `Content`.
#[must_use]
pub fn find(
    sources: &[Source<'_>],
    head: &[u8],
    name: Option<&str>,
    claimed: Option<&MediaType>,
) -> Finding {
    let cut = head.len() > HEAD_MAX;
    let head = head.get(..HEAD_MAX).unwrap_or(head);
    let endings = name
        .filter(|text| text.len() <= NAME_MAX)
        .map(Ending::of_name)
        .unwrap_or_default();
    let (kept, conflicts) = settle(sources);
    let mut comparisons = 0;
    let mut candidates = Vec::new();
    for source in kept {
        let spec = source.spec;
        let made = |evidence, index| Candidate {
            media_type: spec.media_type.clone(),
            evidence,
            rule: Some(RuleRef {
                format: spec.media_type.clone(),
                index,
                presence: source.presence,
                trust: source.trust,
            }),
        };
        if source.trust == Trust::Verified && spec.magic_faults().is_empty() {
            let matched = spec
                .magic
                .iter()
                .position(|rule| matches(rule, head, &mut comparisons));
            candidates.extend(matched.map(|index| made(Evidence::Content, index)));
        }
        let ending = spec.endings.iter().position(|one| endings.contains(one));
        candidates.extend(ending.map(|index| made(Evidence::Name, index)));
    }
    candidates.extend(claimed.map(|media_type| Candidate {
        media_type: media_type.clone(),
        evidence: Evidence::Claim,
        rule: None,
    }));
    candidates.sort_by(|a, b| {
        b.evidence
            .cmp(&a.evidence)
            .then_with(|| a.media_type.cmp(&b.media_type))
    });
    let more = candidates.len() > CANDIDATES_MAX;
    candidates.truncate(CANDIDATES_MAX);
    Finding {
        candidates,
        more,
        cut,
        head_len: head.len(),
        name_shown: name.map(label_to_show).unwrap_or_default(),
        conflicts,
        comparisons,
    }
}

/// Whether `rule` holds in `head`, counting every byte compared. A rule that does not lie wholly inside the head never
/// matches and costs no comparison.
fn matches(rule: &MagicRule, head: &[u8], comparisons: &mut usize) -> bool {
    let Some(end) = rule.offset().checked_add(rule.pattern().len()) else {
        return false;
    };
    let Some(window) = head.get(rule.offset()..end) else {
        return false;
    };
    for (at, (seen, wanted)) in window.iter().zip(rule.pattern()).enumerate() {
        *comparisons += 1;
        let mask = rule
            .mask()
            .and_then(|mask| mask.get(at))
            .copied()
            .unwrap_or(0xFF);
        if seen & mask != wanted & mask {
            return false;
        }
    }
    true
}
