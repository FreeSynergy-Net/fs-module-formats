//! A format opens a thing only when the BYTES prove its media type; a name or a claim alone never does (the row moved here from the fsp crate:
//! a format package never depends on this module, so the question it answers carries only the media type).

use fs_core_format::{FormatSpec, MagicRule};
use fs_core_value::MediaType;
use fs_module_format_finding::{PackageId, Source, find};

fn media(text: &str) -> MediaType {
    MediaType::parse(text).expect("a media type")
}

/// Whether a format of this type is one the finding counts.
fn counted(finding: &fs_module_format_finding::Finding, spec: &FormatSpec) -> bool {
    finding
        .counting()
        .any(|candidate| candidate.media_type == spec.media_type)
}

#[test]
fn a_format_counts_only_when_the_bytes_prove_its_type() {
    let mut pdf = FormatSpec::new(media("application/pdf"));
    pdf.reads = true;
    pdf.magic = vec![MagicRule::exact(0, b"%PDF-")];
    let package = PackageId::new("pdf-reader").expect("a package identity");
    let sources = [Source::installed(package, &pdf)];
    let proven = find(&sources, b"%PDF-1.7 ...", Some("a.pdf"), None);
    assert!(counted(&proven, &pdf));
    let by_name_only = find(&sources, b"plain text", Some("a.pdf"), None);
    assert!(
        !counted(&by_name_only, &pdf),
        "a name never counts against other bytes"
    );
    let other = FormatSpec::new(media("image/png"));
    assert!(!counted(&proven, &other));
}
