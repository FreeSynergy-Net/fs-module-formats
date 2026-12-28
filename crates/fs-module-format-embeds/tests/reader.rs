//! The reader: the embeds of a text, by the two formats, against a host's vocabulary.
//!
//! Pattern: Conformance rows (one test per rule). The vocabulary here knows the kind `Task`; the reader itself does not.

use fs_core_command::{Mode, RefusalCode, Target};
use fs_core_value::{CheckedName, KindName};
use fs_module_format_embeds::{KnownKinds, ReadError, Vocabulary, read_html, read_markdown};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

fn tasks() -> KnownKinds {
    KnownKinds::new([KindName::parse("Task").unwrap()])
}

/// RD-1: an image of a known kind is a render request for that object, with the label kept apart.
#[test]
fn rd1_an_image_of_a_known_kind_is_a_render_request() {
    let text = format!("See ![the task](fs:object/Task/{ID}) now.");
    let all = read_markdown(&text, &tasks()).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].label, "the task");
    let request = all[0].request.as_ref().unwrap();
    assert_eq!(request.command().mode(), Mode::Render);
    assert_eq!(
        request.command().target_text(),
        format!("fs:object/Task/{ID}")
    );
}

/// RD-2: the html element gives the same command as the markdown image (one notation, one command), render being the default.
#[test]
fn rd2_the_element_gives_the_same_command_as_the_image() {
    let md = read_markdown(&format!("![x](fs:object/Task/{ID})"), &tasks()).unwrap();
    for element in [
        format!(r#"<fs-object target="fs:object/Task/{ID}">x</fs-object>"#),
        format!(r#"<fs-object target="fs:object/Task/{ID}" mode="render">x</fs-object>"#),
    ] {
        let html = read_html(&element, &tasks()).unwrap();
        assert_eq!(html.len(), 1);
        assert_eq!(html[0].request, md[0].request, "{element}");
    }
}

/// RD-3: an unknown kind is refused as `word-unknown`, names the target, and stays in the result; the rest of the text is read.
#[test]
fn rd3_an_unknown_kind_is_refused_and_the_rest_is_still_read() {
    let text = format!("![a](fs:object/Goblin/{ID}) and ![b](fs:object/Task/{ID})");
    let all = read_markdown(&text, &tasks()).unwrap();
    assert_eq!(all.len(), 2);
    let refusal = all[0].request.as_ref().unwrap_err();
    assert_eq!(refusal.code, RefusalCode::WordUnknown);
    assert_eq!(refusal.code.as_text(), "word-unknown");
    assert_eq!(
        refusal.detail.as_deref(),
        Some(&*format!("fs:object/Goblin/{ID}"))
    );
    assert!(all[1].request.is_ok());
    let html = read_html(
        &format!(r#"<fs-object target="fs:object/Goblin/{ID}">a</fs-object>"#),
        &tasks(),
    )
    .unwrap();
    assert_eq!(
        html[0].request.as_ref().unwrap_err().code,
        RefusalCode::WordUnknown
    );
}

/// RD-4: only objects of a known kind are shown: a word, a program and a workflow target are unknown to `KnownKinds`.
#[test]
fn rd4_a_word_a_program_and_a_workflow_are_not_known_kinds() {
    for target in [
        "fs:event.list",
        "fs:program/calendars",
        "fs:workflow/object.create",
    ] {
        let all = read_markdown(&format!("![x]({target})"), &tasks()).unwrap();
        assert_eq!(
            all[0].request.as_ref().unwrap_err().code,
            RefusalCode::WordUnknown,
            "{target}"
        );
    }
    let nothing = KnownKinds::default();
    let all = read_markdown(&format!("![x](fs:object/Task/{ID})"), &nothing).unwrap();
    assert!(all[0].request.is_err(), "an empty vocabulary knows nothing");
}

/// RD-5: a link or an element in act mode is not an embed: showing a text never acts.
#[test]
fn rd5_acting_is_skipped() {
    let md = read_markdown(
        &format!("[do it](fs:object/Task/{ID}) [plain](https://example.org)"),
        &tasks(),
    )
    .unwrap();
    assert_eq!(md.len(), 0, "{md:?}");
    let html = read_html(
        &format!(r#"<fs-object target="fs:object/Task/{ID}" mode="act">do it</fs-object>"#),
        &tasks(),
    )
    .unwrap();
    assert_eq!(html.len(), 0, "{html:?}");
}

/// RD-6: a bad target is a refused item in reading order, with the format's own code, and does not stop the rest.
#[test]
fn rd6_a_bad_target_is_a_refused_item_with_the_code_of_its_format() {
    let text = format!("![a](fs:Object/Task/{ID}) ![b](fs:object/Task/{ID})");
    let all = read_markdown(&text, &tasks()).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(
        all[0].request.as_ref().unwrap_err().code.as_text(),
        "markdown-syntax"
    );
    assert!(all[1].request.is_ok());
    let html = read_html(r"<fs-object>x</fs-object>", &tasks()).unwrap();
    assert_eq!(
        html[0].request.as_ref().unwrap_err().code.as_text(),
        "html-fs-object-syntax"
    );
}

/// RD-7: the whole text is refused when the format's bound is broken, with the format's fault inside.
#[test]
fn rd7_a_text_beyond_the_bounds_is_refused_as_a_whole() {
    let big = "a".repeat((1 << 20) + 1);
    assert!(matches!(
        read_markdown(&big, &tasks()),
        Err(ReadError::Markdown(_))
    ));
    assert!(matches!(read_html(&big, &tasks()), Err(ReadError::Html(_))));
}

/// RD-8: the vocabulary is the host's: another host (here a closure-free struct) shows other things without the reader changing.
#[test]
fn rd8_the_vocabulary_is_the_hosts() {
    struct Everything;
    impl Vocabulary for Everything {
        fn knows(&self, _: &Target) -> bool {
            true
        }
    }
    let all = read_markdown("![x](fs:program/calendars)", &Everything).unwrap();
    assert!(all[0].request.is_ok());
}
