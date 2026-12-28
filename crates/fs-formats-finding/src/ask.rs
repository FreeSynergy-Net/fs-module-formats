//! The one sanctioned way to ask a format declaration about a finding.
//!
//! Pattern: Adapter - a declaration of a format package answers a plain media type (it never sees a `Finding`: a format package does not depend on
//! this module). This function asks it ONLY with the media types of candidates that COUNT (the bytes prove them); a finding that holds a name or a
//! claim alone asks nothing, so a name never opens a format the bytes do not prove.

use fs_format_fsp::Declared;

use crate::Finding;

/// Whether `declaration` handles what the finding describes: it is asked once per counting candidate and never with anything else.
#[must_use]
pub fn handled_by(finding: &Finding, declaration: &impl Declared) -> bool {
    finding
        .counting()
        .any(|candidate| declaration.answers(&candidate.media_type))
}
