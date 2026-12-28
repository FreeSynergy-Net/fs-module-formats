//! Conflicts between packages: who is left out, who keeps an answer, and how the packages are named.

mod common;

use common::{counted, media, pkg, spec};
use fs_core_format::MagicRule;
use fs_module_format_finding::{Presence, Source, Trust, find};

#[test]
fn an_installed_package_and_its_own_catalog_copy_are_no_conflict() {
    let pdf = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let sources = [
        Source::installed(pkg("reader"), &pdf),
        Source::catalog_copy(pkg("reader"), &pdf, Trust::Verified),
    ];
    let finding = find(&sources, b"%PDF-1.4", None, None);
    assert_eq!(finding.conflicts(), []);
    assert_eq!(counted(&finding), ["application/pdf"]);
    assert!(
        finding.candidates()[0].is_installed_match(),
        "the installed declaration is preferred"
    );
}

#[test]
fn a_catalog_copy_of_another_package_never_removes_an_installed_candidate() {
    let pdf = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let hijack = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%P")]);
    let sources = [
        Source::installed(pkg("reader"), &pdf),
        Source::catalog_copy(pkg("listing"), &hijack, Trust::Unverified),
    ];
    let finding = find(&sources, b"%PDF-1.4", None, None);
    assert_eq!(counted(&finding), ["application/pdf"]);
    assert!(finding.candidates()[0].is_installed_match());
    let [conflict] = finding.conflicts() else {
        panic!("one conflict listed")
    };
    assert!(conflict.installed_kept);
    let names: Vec<(&str, Presence)> = conflict
        .parties
        .iter()
        .map(|p| (p.package.as_str(), p.presence))
        .collect();
    assert_eq!(
        names,
        [
            ("listing", Presence::CatalogCopy),
            ("reader", Presence::Installed)
        ]
    );
    assert!(
        !finding.needs_person(),
        "a listing alone cannot make the person decide"
    );
}

#[test]
fn two_different_installed_packages_of_one_type_are_a_conflict_both_out_and_listed() {
    let first = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let second = spec(
        "application/pdf",
        &["pdf"],
        vec![MagicRule::exact(0, b"%P")],
    );
    let other = spec("text/plain", &["txt"], vec![]);
    let sources = [
        Source::installed(pkg("one"), &first),
        Source::installed(pkg("two"), &second),
        Source::installed(pkg("three"), &other),
    ];
    let finding = find(&sources, b"%PDF-1.4", Some("a.txt"), None);
    let [conflict] = finding.conflicts() else {
        panic!("one conflict listed")
    };
    assert_eq!(conflict.media_type, media("application/pdf"));
    assert!(!conflict.installed_kept);
    let ids: Vec<&str> = conflict
        .parties
        .iter()
        .map(|p| p.package.as_str())
        .collect();
    assert_eq!(ids, ["one", "two"]);
    assert_eq!(counted(&finding), ["text/plain"]);
    assert!(finding.needs_person());
}

#[test]
fn catalog_copies_of_different_packages_alone_are_a_conflict_both_out() {
    let a = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let b = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%P")]);
    let sources = [
        Source::catalog_copy(pkg("a"), &a, Trust::Verified),
        Source::catalog_copy(pkg("b"), &b, Trust::Verified),
    ];
    let finding = find(&sources, b"%PDF-1.4", None, None);
    assert_eq!(finding.candidates(), []);
    assert_eq!(finding.conflicts().len(), 1);
    assert!(finding.needs_person());
}

#[test]
fn a_package_identity_is_checked() {
    assert!(fs_module_format_finding::PackageId::new("").is_none());
    assert!(fs_module_format_finding::PackageId::new("a\nb").is_none());
    // The identities of a conflict are shown to a person: no character that hides or reorders text.
    for hidden in [
        "\u{202E}",
        "\u{200B}",
        "\u{FEFF}",
        "\u{3164}",
        "\u{E0100}",
        "\u{200D}",
        "\u{FE0F}",
        "\u{180B}",
    ] {
        let text = format!("pack{hidden}age");
        assert!(
            fs_module_format_finding::PackageId::new(&text).is_none(),
            "{hidden:?}"
        );
    }
    assert!(fs_module_format_finding::PackageId::new(&"x".repeat(129)).is_none());
    assert!(fs_module_format_finding::PackageId::new(&"x".repeat(128)).is_some());
}
