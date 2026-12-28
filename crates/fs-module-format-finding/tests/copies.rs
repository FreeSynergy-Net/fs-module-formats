//! Several copies of ONE package: they are one party, never a conflict by themselves, and the best copy gives the candidate.

mod common;

use common::{counted, media, pkg, spec};
use fs_core_format::MagicRule;
use fs_module_format_finding::{Finding, Presence, Source, Trust, find};

fn shuffled<T: Clone>(items: &[T], seed: u64) -> Vec<T> {
    let mut out = items.to_vec();
    let mut state = seed;
    for at in (1..out.len()).rev() {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let other = usize::try_from(state >> 33).expect("fits") % (at + 1);
        out.swap(at, other);
    }
    out
}

fn parties(finding: &Finding) -> Vec<(String, Presence)> {
    finding
        .conflicts()
        .iter()
        .flat_map(|conflict| conflict.parties.iter())
        .map(|party| (party.package.as_str().to_owned(), party.presence))
        .collect()
}

#[test]
fn two_catalog_copies_of_one_package_are_no_conflict_and_one_candidate() {
    let old = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let new = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%P")]);
    let sources = [
        Source::catalog_copy(pkg("reader"), &old, Trust::Verified),
        Source::catalog_copy(pkg("reader"), &new, Trust::Verified),
    ];
    let finding = find(&sources, b"%PDF-1.4", None, None);
    assert_eq!(finding.conflicts(), []);
    assert_eq!(counted(&finding), ["application/pdf"]);
    assert!(!finding.needs_person());
}

#[test]
fn the_best_copy_of_a_package_gives_the_candidate() {
    let strict = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let other = spec("application/pdf", &[], vec![MagicRule::exact(0, b"ZZ")]);
    let sources = [
        Source::catalog_copy(pkg("reader"), &other, Trust::Verified),
        Source::catalog_copy(pkg("reader"), &strict, Trust::Unverified),
        Source::installed(pkg("reader"), &strict),
    ];
    let finding = find(&sources, b"%PDF-1.4", None, None);
    assert!(finding.candidates()[0].is_installed_match());
    let catalog = [sources[0].clone(), sources[1].clone()];
    let finding = find(&catalog, b"ZZ", None, None);
    assert_eq!(
        counted(&finding),
        ["application/pdf"],
        "verified wins over unverified"
    );
}

#[test]
fn two_copies_of_a_and_one_of_b_are_a_conflict_with_each_package_once() {
    let one = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let two = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%P")]);
    let sources = [
        Source::catalog_copy(pkg("a"), &one, Trust::Verified),
        Source::catalog_copy(pkg("a"), &two, Trust::Verified),
        Source::catalog_copy(pkg("b"), &one, Trust::Verified),
    ];
    let finding = find(&sources, b"%PDF-1.4", None, None);
    assert_eq!(finding.conflicts()[0].media_type, media("application/pdf"));
    assert_eq!(
        parties(&finding),
        [
            ("a".to_owned(), Presence::CatalogCopy),
            ("b".to_owned(), Presence::CatalogCopy)
        ]
    );
    assert_eq!(finding.candidates(), []);
}

#[test]
fn an_installed_copy_makes_its_package_party_installed() {
    let one = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let two = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%P")]);
    let sources = [
        Source::catalog_copy(pkg("a"), &two, Trust::Verified),
        Source::installed(pkg("a"), &one),
        Source::catalog_copy(pkg("b"), &one, Trust::Verified),
    ];
    let finding = find(&sources, b"%PDF-1.4", None, None);
    assert_eq!(
        parties(&finding),
        [
            ("a".to_owned(), Presence::Installed),
            ("b".to_owned(), Presence::CatalogCopy)
        ]
    );
}

#[test]
fn shuffled_order_gives_the_same_finding_for_copies_and_for_a_conflict() {
    let one = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let two = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%P")]);
    let alone = [
        Source::catalog_copy(pkg("a"), &one, Trust::Verified),
        Source::catalog_copy(pkg("a"), &two, Trust::Verified),
    ];
    let mixed = [
        alone[0].clone(),
        alone[1].clone(),
        Source::catalog_copy(pkg("b"), &one, Trust::Verified),
    ];
    for group in [&alone[..], &mixed[..]] {
        let expected = find(group, b"%PDF-1.4", None, None);
        for seed in 0..32 {
            let order = shuffled(group, seed);
            let got = find(&order, b"%PDF-1.4", None, None);
            assert_eq!(got.conflicts(), expected.conflicts());
            assert_eq!(got.candidates(), expected.candidates());
        }
    }
}
