//! What counts and what does not: the order of the evidence, disagreement, ambiguity, trust, installation and conflicts.

mod common;

use common::{counted, media, pkg, spec};
use fs_core_format::MagicRule;
use fs_module_format_finding::{Evidence, Presence, Source, Trust, find};

#[test]
fn bytes_beat_name_beat_claim() {
    assert!(Evidence::Claim < Evidence::Name && Evidence::Name < Evidence::Content);
    let pdf = spec(
        "application/pdf",
        &["pdf"],
        vec![MagicRule::exact(0, b"%PDF")],
    );
    let text = spec("text/plain", &["txt"], vec![]);
    let sources = [
        Source::installed(pkg("p"), &pdf),
        Source::installed(pkg("p"), &text),
    ];
    let claim = media("text/html");
    let finding = find(&sources, b"%PDF-1.4", Some("note.txt"), Some(&claim));
    assert_eq!(counted(&finding), ["application/pdf"]);
    assert_eq!(finding.candidates().len(), 3);
}

#[test]
fn a_claim_of_pdf_over_the_bytes_of_a_program_counts_the_program_and_disagrees() {
    let pdf = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let program = spec(
        "application/x-program",
        &[],
        vec![MagicRule::exact(0, b"\x7fELF")],
    );
    let sources = [
        Source::installed(pkg("p"), &pdf),
        Source::installed(pkg("p"), &program),
    ];
    let claim = media("application/pdf");
    let finding = find(&sources, b"\x7fELF....", None, Some(&claim));
    assert_eq!(counted(&finding), ["application/x-program"]);
    assert!(finding.disagrees());
    assert!(finding.needs_person());
}

#[test]
fn the_same_type_by_name_and_by_bytes_agrees() {
    let pdf = spec(
        "application/pdf",
        &["pdf"],
        vec![MagicRule::exact(0, b"%PDF")],
    );
    let finding = find(
        &[Source::installed(pkg("p"), &pdf)],
        b"%PDF-1.4",
        Some("a.pdf"),
        None,
    );
    assert!(!finding.disagrees());
    assert!(!finding.needs_person());
}

#[test]
fn a_markdown_name_over_plain_text_bytes_names_the_difference_and_never_hides_it() {
    let markdown = spec("text/markdown", &["md"], vec![]);
    let plain = spec("text/plain", &[], vec![MagicRule::exact(0, b"# ")]);
    let sources = [
        Source::installed(pkg("p"), &markdown),
        Source::installed(pkg("p"), &plain),
    ];
    let finding = find(&sources, b"# title", Some("a.md"), None);
    assert_eq!(counted(&finding), ["text/plain"]);
    assert!(finding.disagrees());
}

#[test]
fn ambiguous_magic_keeps_both_in_the_order_of_the_type_name_and_never_picks() {
    let b = spec("application/x-b", &[], vec![MagicRule::exact(0, b"AB")]);
    let a = spec("application/x-a", &[], vec![MagicRule::exact(0, b"AB")]);
    let finding = find(
        &[
            Source::installed(pkg("p"), &b),
            Source::installed(pkg("p"), &a),
        ],
        b"ABCD",
        None,
        None,
    );
    assert_eq!(counted(&finding), ["application/x-a", "application/x-b"]);
    assert!(finding.ambiguous());
    assert!(finding.needs_person());
}

#[test]
fn a_polyglot_keeps_one_answer_per_format_each_with_its_own_rule() {
    let zip = spec(
        "application/zip",
        &[],
        vec![MagicRule::exact(0, b"PK"), MagicRule::exact(4, b"%P")],
    );
    let pdf = spec(
        "application/pdf",
        &[],
        vec![MagicRule::exact(0, b"x?"), MagicRule::exact(4, b"%P")],
    );
    let finding = find(
        &[
            Source::installed(pkg("p"), &zip),
            Source::installed(pkg("p"), &pdf),
        ],
        b"PK\x03\x04%PDF",
        None,
        None,
    );
    let rules: Vec<(String, usize)> = finding
        .counting()
        .map(|one| {
            let rule = one.rule.as_ref().expect("a rule");
            (rule.format.as_str().to_owned(), rule.index)
        })
        .collect();
    assert_eq!(
        rules,
        [
            ("application/pdf".to_owned(), 1),
            ("application/zip".to_owned(), 0)
        ]
    );
    assert!(finding.ambiguous() && finding.needs_person());
}

#[test]
fn a_rule_with_a_pattern_under_the_floor_never_gives_content() {
    let weak = spec(
        "application/x-weak",
        &["weak"],
        vec![MagicRule::exact(0, b"M")],
    );
    assert_ne!(weak.faults().len(), 0);
    let finding = find(
        &[Source::installed(pkg("p"), &weak)],
        b"MZ....",
        Some("a.weak"),
        None,
    );
    assert_eq!(finding.candidates().len(), 1);
    assert_eq!(finding.candidates()[0].evidence, Evidence::Name);
}

#[test]
fn an_unverified_declaration_gives_at_most_name_evidence() {
    let pdf = spec(
        "application/pdf",
        &["pdf"],
        vec![MagicRule::exact(0, b"%PDF")],
    );
    let unverified = Source {
        trust: Trust::Unverified,
        ..Source::installed(pkg("p"), &pdf)
    };
    let by_bytes = find(std::slice::from_ref(&unverified), b"%PDF-1.4", None, None);
    assert_eq!(by_bytes.candidates(), []);
    let by_name = find(
        std::slice::from_ref(&unverified),
        b"%PDF-1.4",
        Some("a.pdf"),
        None,
    );
    assert_eq!(by_name.candidates().len(), 1);
    assert_eq!(by_name.candidates()[0].evidence, Evidence::Name);
    // Installed but not verified: a name match is still never an automatic one.
    assert!(!by_name.candidates()[0].is_installed_match());
}

#[test]
fn a_catalog_copy_is_marked_and_is_never_an_installed_match() {
    let pdf = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let copy = Source::catalog_copy(pkg("p"), &pdf, Trust::Verified);
    let finding = find(&[copy], b"%PDF-1.4", None, None);
    let candidate = &finding.candidates()[0];
    assert_eq!(candidate.evidence, Evidence::Content);
    assert_eq!(
        candidate.rule.as_ref().map(|r| r.presence),
        Some(Presence::CatalogCopy)
    );
    assert!(!candidate.is_installed_match());
    let installed = find(
        &[Source::installed(pkg("p"), &pdf)],
        b"%PDF-1.4",
        None,
        None,
    );
    assert!(installed.candidates()[0].is_installed_match());
}

#[test]
fn a_candidate_always_carries_the_type_of_the_declaring_format() {
    // A package that wants the bytes of PDF can only get its OWN type out of them.
    let own = spec(
        "application/x-mine",
        &[],
        vec![MagicRule::exact(0, b"%PDF")],
    );
    let finding = find(
        &[Source::installed(pkg("p"), &own)],
        b"%PDF-1.4",
        None,
        None,
    );
    assert_eq!(counted(&finding), ["application/x-mine"]);
    let rule = finding.candidates()[0].rule.as_ref().expect("a rule");
    assert_eq!(rule.format, own.media_type);
}

#[test]
fn a_mask_wildcard_only_declaration_gives_no_content() {
    let wild = spec(
        "application/x-wild",
        &[],
        vec![MagicRule::masked(0, b"ab", &[0, 0])],
    );
    let finding = find(&[Source::installed(pkg("p"), &wild)], b"zz", None, None);
    assert_eq!(finding.candidates(), []);
}

#[test]
fn a_masked_rule_next_to_an_exact_one_compares_only_the_masked_bits() {
    let masked = spec(
        "application/x-masked",
        &[],
        vec![
            MagicRule::exact(8, b"zz"),
            MagicRule::masked(0, &[0xA0, 0x01, 0x02], &[0xF0, 0xFF, 0xFF]),
        ],
    );
    let finding = find(
        &[Source::installed(pkg("p"), &masked)],
        &[0xAF, 0x01, 0x02],
        None,
        None,
    );
    assert_eq!(
        finding.candidates()[0].rule.as_ref().map(|r| r.index),
        Some(1)
    );
}

#[test]
fn an_exact_rule_next_to_an_all_zero_mask_rule_gives_no_content_for_any_head() {
    let attack = spec(
        "application/x-attack",
        &[],
        vec![
            MagicRule::exact(0, b"%PDF"),
            MagicRule::masked(0, b"\0\0", b"\0\0"),
        ],
    );
    let finding = find(
        &[Source::installed(pkg("p"), &attack)],
        b"any other file",
        None,
        None,
    );
    assert_eq!(finding.candidates(), []);
}
