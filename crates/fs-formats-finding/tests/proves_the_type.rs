//! A format opens a thing only when the BYTES prove its media type; a name or a claim alone never does (the row moved here from the fsp crate:
//! a format package never depends on this module, so the question it answers carries only the media type).

use fs_core_format::{FormatSpec, MagicRule};
use fs_core_value::MediaType;
use fs_format_fsp::Declared;
use fs_formats_finding::{PackageId, Source, find, handled_by};

fn media(text: &str) -> MediaType {
    MediaType::parse(text).expect("a media type")
}

/// Whether a format of this type is one the finding counts.
fn counted(finding: &fs_formats_finding::Finding, spec: &FormatSpec) -> bool {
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

#[test]
fn a_declaration_is_asked_only_with_the_types_that_count() {
    let mut pdf = FormatSpec::new(media("application/pdf"));
    pdf.reads = true;
    pdf.magic = vec![MagicRule::exact(0, b"%PDF-")];
    let package = PackageId::new("pdf-reader").expect("a package identity");
    let sources = [Source::installed(package, &pdf)];
    let proven = find(&sources, b"%PDF-1.7 ...", Some("a.pdf"), None);
    assert!(handled_by(&proven, &pdf));
    let by_name_only = find(&sources, b"plain text", Some("a.pdf"), None);
    assert!(
        !handled_by(&by_name_only, &pdf),
        "a name alone asks nothing"
    );
    /// A declaration that records what it was asked.
    struct Spy(std::cell::RefCell<Vec<String>>);
    impl Declared for Spy {
        fn answers(&self, media_type: &MediaType) -> bool {
            self.0.borrow_mut().push(media_type.to_string());
            false
        }
    }
    let spy = Spy(std::cell::RefCell::new(Vec::new()));
    assert!(!handled_by(&by_name_only, &spy));
    assert!(
        spy.0.borrow().is_empty(),
        "nothing is asked for a finding whose bytes prove nothing"
    );
}
