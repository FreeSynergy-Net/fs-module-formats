//! The bounds of the scan and the determinism of the answer: rule counts, the candidate cap, input order.

mod common;

use common::{counted, pkg, spec};
use fs_core_format::{FormatSpec, MAGIC_PATTERN_MAX, MAGIC_RULES_MAX, MagicRule};
use fs_module_format_finding::{CANDIDATES_MAX, HEAD_MAX, Source, find};

fn many_matching(count: usize) -> Vec<FormatSpec> {
    (0..count)
        .map(|n| {
            spec(
                &format!("application/x-{n:02}"),
                &[],
                vec![MagicRule::exact(0, b"AB")],
            )
        })
        .collect()
}

/// A fixed shuffle (no random source): the same permutation for the same seed.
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

#[test]
fn nine_rules_in_one_declaration_are_refused_and_give_no_content() {
    let rules = (0..=MAGIC_RULES_MAX)
        .map(|_| MagicRule::exact(0, b"AB"))
        .collect();
    let nine = spec("application/x-nine", &[], rules);
    assert_ne!(nine.faults().len(), 0);
    let finding = find(&[Source::installed(pkg("p"), &nine)], b"ABCD", None, None);
    assert_eq!(finding.candidates(), []);
}

#[test]
fn a_thousand_declarations_of_eight_rules_compare_a_bounded_number_of_bytes() {
    let specs: Vec<FormatSpec> = (0..1_000)
        .map(|n| {
            let rules = (0..MAGIC_RULES_MAX)
                .map(|at| MagicRule::exact(at * 1_000, &[0xEE; MAGIC_PATTERN_MAX]))
                .collect();
            spec(&format!("application/x-{n}"), &[], rules)
        })
        .collect();
    let sources: Vec<Source<'_>> = specs
        .iter()
        .enumerate()
        .map(|(n, one)| Source::installed(pkg(&format!("package-{n}")), one))
        .collect();
    let head = vec![0_u8; HEAD_MAX];
    let finding = find(&sources, &head, None, None);
    assert_eq!(finding.candidates(), []);
    assert_eq!(
        finding.comparisons(),
        1_000 * MAGIC_RULES_MAX,
        "each rule stops at its first byte"
    );
    let worst = vec![0xEE_u8; HEAD_MAX];
    let all = find(&sources, &worst, None, None);
    assert!(all.comparisons() <= 1_000 * MAGIC_RULES_MAX * MAGIC_PATTERN_MAX);
    assert!(all.more(), "a thousand matches are cut at the cap");
}

#[test]
fn more_than_sixteen_matches_keep_sixteen_in_a_fixed_order_and_say_so() {
    let specs = many_matching(20);
    let sources: Vec<Source<'_>> = specs
        .iter()
        .enumerate()
        .map(|(n, one)| Source::installed(pkg(&format!("package-{n}")), one))
        .collect();
    let finding = find(&sources, b"ABCD", None, None);
    assert_eq!(finding.candidates().len(), CANDIDATES_MAX);
    assert!(finding.more());
    assert!(
        finding.needs_person(),
        "the open decision must ask, not choose"
    );
    let names = counted(&finding);
    assert_eq!(names.first().map(String::as_str), Some("application/x-00"));
    assert_eq!(names.last().map(String::as_str), Some("application/x-15"));
}

#[test]
fn exactly_sixteen_matches_are_not_more() {
    let specs = many_matching(CANDIDATES_MAX);
    let sources: Vec<Source<'_>> = specs
        .iter()
        .enumerate()
        .map(|(n, one)| Source::installed(pkg(&format!("package-{n}")), one))
        .collect();
    let finding = find(&sources, b"ABCD", None, None);
    assert_eq!(finding.candidates().len(), CANDIDATES_MAX);
    assert!(!finding.more());
}

#[test]
fn the_same_input_in_shuffled_order_gives_the_identical_finding() {
    let specs = many_matching(23);
    let sources: Vec<Source<'_>> = specs
        .iter()
        .enumerate()
        .map(|(n, one)| Source::installed(pkg(&format!("package-{n}")), one))
        .collect();
    let claim = common::media("application/x-claimed");
    let reference = find(&sources, b"ABCD", Some("a.bin"), Some(&claim));
    assert!(reference.more());
    assert_eq!(
        reference,
        find(&sources, b"ABCD", Some("a.bin"), Some(&claim))
    );
    for seed in 1..=8 {
        let order = shuffled(&sources, seed);
        let again = find(&order, b"ABCD", Some("a.bin"), Some(&claim));
        assert_eq!(again, reference, "permutation {seed}");
        assert_eq!(again.candidates(), reference.candidates());
        assert_eq!(again.more(), reference.more());
    }
}

#[test]
fn the_finder_holds_no_formats_of_its_own() {
    let finding = find(&[], b"%PDF-1.4 PK MZ \x7fELF", Some("a.pdf"), None);
    assert!(
        finding.candidates().is_empty(),
        "zero rules give an unknown, never a default"
    );
}
