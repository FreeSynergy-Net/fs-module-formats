//! The media finder over the sniffer: one proven type is the answer; nothing proven, an ambiguous head and a catalog copy are no answer.

use fs_core_format::{FormatSpec, MagicRule};
use fs_core_object_host::MediaFinder;
use fs_core_value::{CheckedName, KindKey, MediaType};
use fs_formats_finding::{PackageId, Presence, Trust};
use fs_formats_media::{Declared, FindingMedia};

fn spec(media: &str, rules: Vec<MagicRule>) -> FormatSpec {
    let mut spec = FormatSpec::new(MediaType::parse(media).unwrap());
    spec.reads = true;
    spec.shapes = vec![KindKey::parse("document").unwrap()];
    spec.magic = rules;
    spec
}

fn pkg(name: &str) -> PackageId {
    PackageId::new(name).unwrap()
}

fn png() -> Declared {
    Declared::installed(
        pkg("pictures"),
        spec("image/png", vec![MagicRule::exact(0, b"\x89PNG")]),
    )
}

#[test]
fn m1_bytes_that_prove_one_installed_type_give_that_type() {
    let finder = FindingMedia::new(vec![png()]);
    assert_eq!(
        finder.find(b"\x89PNG\r\n\x1a\nrest").as_deref(),
        Some("image/png")
    );
}

#[test]
fn m2_unproven_bytes_and_an_empty_head_give_no_answer() {
    let finder = FindingMedia::new(vec![png()]);
    assert_eq!(finder.find(b"plain words"), None);
    assert_eq!(finder.find(b""), None);
    assert_eq!(FindingMedia::default().find(b"\x89PNG"), None);
}

#[test]
fn m3_a_head_that_two_packages_prove_is_ambiguous_and_gives_no_answer() {
    let other = Declared::installed(
        pkg("other-pictures"),
        spec("image/x-other", vec![MagicRule::exact(0, b"\x89PNG")]),
    );
    let finder = FindingMedia::new(vec![png(), other]);
    assert_eq!(finder.find(b"\x89PNG\r\n"), None);
}

#[test]
fn m4_a_catalog_copy_never_gives_an_answer() {
    let rule = || spec("image/png", vec![MagicRule::exact(0, b"\x89PNG")]);
    let copy = Declared::with(
        pkg("pictures"),
        rule(),
        Trust::Verified,
        Presence::CatalogCopy,
    );
    assert_eq!(FindingMedia::new(vec![copy]).find(b"\x89PNG\r\n"), None);
    let unverified = Declared::with(
        pkg("pictures"),
        rule(),
        Trust::Unverified,
        Presence::Installed,
    );
    assert_eq!(FindingMedia::new(vec![unverified]).find(b"\x89PNG"), None);
}
