//! The head and the name: empty, at the cap, past the cap, and names that carry control characters.

mod common;

use common::{counted, media, pkg, spec};
use fs_core_format::{LABEL_MAX, MAGIC_REACH_MAX, MagicRule};
use fs_module_format_finding::{Evidence, HEAD_MAX, NAME_MAX, Source, find};

#[test]
fn the_head_cap_is_the_reach_a_rule_may_have() {
    assert_eq!(HEAD_MAX, MAGIC_REACH_MAX);
}

#[test]
fn an_empty_head_without_name_or_claim_is_an_empty_finding_not_a_panic() {
    let pdf = spec(
        "application/pdf",
        &["pdf"],
        vec![MagicRule::exact(0, b"%PDF")],
    );
    let finding = find(&[Source::installed(pkg("p"), &pdf)], b"", None, None);
    assert_eq!(finding.candidates(), []);
    assert!(!finding.cut());
    assert_eq!(finding.head_len(), 0);
    assert_eq!(finding.name_shown(), "");
    assert!(!finding.needs_person());
}

#[test]
fn an_empty_head_with_a_name_gives_name_evidence_and_never_content() {
    let pdf = spec(
        "application/pdf",
        &["pdf"],
        vec![MagicRule::exact(0, b"%PDF")],
    );
    let finding = find(
        &[Source::installed(pkg("p"), &pdf)],
        b"",
        Some("a.pdf"),
        None,
    );
    assert_eq!(finding.candidates().len(), 1);
    assert_eq!(finding.candidates()[0].evidence, Evidence::Name);
}

#[test]
fn a_head_of_exactly_the_cap_is_whole_and_one_byte_more_is_cut_with_the_same_answer() {
    let pdf = spec("application/pdf", &[], vec![MagicRule::exact(0, b"%PDF")]);
    let sources = [Source::installed(pkg("p"), &pdf)];
    let mut head = vec![0_u8; HEAD_MAX];
    head[..4].copy_from_slice(b"%PDF");
    let whole = find(&sources, &head, None, None);
    assert!(!whole.cut());
    assert_eq!(whole.head_len(), HEAD_MAX);
    assert_eq!(counted(&whole), ["application/pdf"]);
    head.push(0);
    let longer = find(&sources, &head, None, None);
    assert!(longer.cut());
    assert_eq!(longer.head_len(), HEAD_MAX);
    assert_eq!(longer.candidates(), whole.candidates());
}

#[test]
fn a_rule_ending_at_the_last_byte_of_the_head_is_found_and_one_past_it_is_refused() {
    let last = spec(
        "application/x-last",
        &[],
        vec![MagicRule::exact(HEAD_MAX - 2, b"zz")],
    );
    let mut head = vec![0_u8; HEAD_MAX];
    head[HEAD_MAX - 2..].copy_from_slice(b"zz");
    let found = find(&[Source::installed(pkg("p"), &last)], &head, None, None);
    assert_eq!(counted(&found), ["application/x-last"]);

    let past = spec(
        "application/x-past",
        &[],
        vec![MagicRule::exact(HEAD_MAX - 1, b"zz")],
    );
    assert!(
        !past.faults().is_empty(),
        "the package is refused by faults"
    );
    let longer = [head.as_slice(), b"zz"].concat();
    let none = find(&[Source::installed(pkg("p"), &past)], &longer, None, None);
    assert!(
        none.candidates().is_empty(),
        "the finder never gives content for it"
    );
}

#[test]
fn hostile_names_are_shown_on_one_line_escaped_and_bounded() {
    let spec_md = spec("text/markdown", &["md"], vec![]);
    let sources = [Source::installed(pkg("p"), &spec_md)];
    let names = [
        "line\nbreak.md".to_owned(),
        "esc\u{1b}[31mred.md".to_owned(),
        "nul\0byte.md".to_owned(),
        "bidi\u{202e}dm.exe".to_owned(),
        "bad\u{fffd}text.md".to_owned(),
        format!("{}.md", "a".repeat(10_000)),
    ];
    for name in &names {
        let finding = find(&sources, b"", Some(name), None);
        let shown = finding.name_shown();
        assert!(shown.len() <= LABEL_MAX, "{shown:?}");
        assert!(
            !shown
                .chars()
                .any(|c| matches!(c, '\n' | '\r' | '\0' | '\u{1b}' | '\u{202e}')),
            "{shown:?}"
        );
        for output in [format!("{finding:?}"), finding.name_shown().to_owned()] {
            assert!(!output.contains(name.as_str()) || name.len() <= LABEL_MAX);
            assert!(output.len() < 4_000, "no raw long name in any output");
        }
    }
}

#[test]
fn a_name_over_the_cap_gives_no_ending_but_never_hides_the_content_answer() {
    let pdf = spec(
        "application/pdf",
        &["pdf"],
        vec![MagicRule::exact(0, b"%PDF")],
    );
    let sources = [Source::installed(pkg("p"), &pdf)];
    let fits = format!("{}.pdf", "a".repeat(NAME_MAX - 4));
    let over = format!("{}.pdf", "a".repeat(NAME_MAX - 3));
    let with_name = find(&sources, b"", Some(&fits), None);
    assert_eq!(with_name.candidates().len(), 1, "a name at the cap is read");
    let ignored = find(&sources, b"", Some(&over), None);
    assert_eq!(ignored.candidates(), []);
    assert!(ignored.name_shown().len() <= LABEL_MAX);
    let bytes = find(&sources, b"%PDF-1.7", Some(&over), None);
    assert_eq!(counted(&bytes), ["application/pdf"]);
}

#[test]
fn a_hostile_claim_is_already_folded_and_never_becomes_content() {
    let claim = media("Application/PDF; charset=evil");
    assert_eq!(claim.as_str(), "application/pdf");
    let finding = find(&[], b"anything", None, Some(&claim));
    assert_eq!(finding.candidates().len(), 1);
    assert_eq!(finding.candidates()[0].evidence, Evidence::Claim);
    assert!(finding.candidates()[0].rule.is_none());
    assert!(!finding.candidates()[0].is_installed_match());
}
