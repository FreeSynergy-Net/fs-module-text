//! `InlineText` as a value kind: the kit rules of `ValueKind`, and the check of a whole edit against the data of the field.
//!
//! Pattern: Contract test (`check_value_kind`) and Scenario test – the marks and targets come from the FIELD, never from
//! the kind.

use fs_document::{Inline as _, InlineText, Mark, MarkKind, MentionValue, Text};
use fs_text::{InlineTextKind, TextKinds};
use fs_types::WholeChecks as _;
use fs_types::value_kind::check_value_kind;
use fs_types::{
    AllowedMarks, BasicType, CheckedName, FieldDescription, FieldPath, MarkName, PartName,
    PartValue, Piece, RecordAddress, RecordProblem, Targets, TypeProblem, ValueKind as _,
    ValueKindName, WholeEdit, WholeValue, Written,
};

fn location() -> ValueKindName {
    ValueKindName::parse("Location").unwrap()
}

fn mention() -> Mark {
    let address = RecordAddress::parse(
        "freesynergy://local/place?id=urn:uuid:0194a3f0-0000-7000-8000-000000000001",
    )
    .unwrap();
    Mark::mention(3, 5, MentionValue::new(address, location()).unwrap())
}

fn text_with(marks: Vec<Mark>) -> InlineText {
    let mut t = InlineText::new(Text::new("in HH, next door")).unwrap();
    for m in marks {
        t.add_mark(m).unwrap();
    }
    t
}

/// A field `where` of `inlineText` with these allowed marks and targets.
fn field(marks: &[&str], targets: &[&str]) -> FieldDescription {
    FieldDescription::new("where", BasicType::InlineText)
        .marks(AllowedMarks::of(
            marks.iter().map(|m| MarkName::parse(m).unwrap()),
        ))
        .targets(Targets::of(targets.iter().map(|t| ValueKindName::parse(t).unwrap())).unwrap())
}

fn edit(text: &InlineText) -> WholeEdit {
    let path = FieldPath::field(PartName::parse("where").unwrap());
    WholeEdit::set(path, ValueKindName::inline_text(), text.to_whole())
}

fn issues(text: &InlineText, field: &FieldDescription) -> Vec<(String, RecordProblem)> {
    edit(text)
        .check(field, &TextKinds::new())
        .err()
        .into_iter()
        .flatten()
        .map(|i| (i.field, i.problem))
        .collect()
}

#[test]
fn the_kind_keeps_the_rules_of_a_value_kind() {
    let kind = InlineTextKind::new();
    assert_eq!(check_value_kind(&kind, &[], &[]), []);
    assert_eq!(kind.name(), &ValueKindName::inline_text());
    let parts: Vec<_> = kind.parts().iter().map(|p| p.name().as_str()).collect();
    assert_eq!(parts, ["text", "marks"]);
    assert_eq!(kind.check(&Written::new("x")), Err(TypeProblem::NotALeaf));
}

#[test]
fn the_registry_finds_the_kind_by_name_and_nothing_else() {
    let kinds = TextKinds::new();
    assert!(kinds.find(&ValueKindName::inline_text()).is_some());
    assert!(kinds.find(&location()).is_none());
}

#[test]
fn a_plain_text_is_checked_and_comes_back_canonical() {
    let plain = text_with(vec![]);
    let checked = edit(&plain)
        .check(&field(&[], &[]), &TextKinds::new())
        .unwrap();
    assert_eq!(checked.value(), Some(&plain.to_whole()));
}

#[test]
fn a_mention_passes_when_the_field_lists_the_mark_and_the_target() {
    let text = text_with(vec![mention()]);
    assert_eq!(issues(&text, &field(&["mention"], &["Location"])), []);
}

#[test]
fn a_mention_is_refused_when_the_field_does_not_list_the_mark() {
    let text = text_with(vec![mention()]);
    let found = issues(&text, &field(&[], &["Location"]));
    assert_eq!(
        found,
        [(
            "where/marks".to_owned(),
            RecordProblem::Value(TypeProblem::NotInList)
        )]
    );
}

#[test]
fn a_mention_is_refused_when_the_field_does_not_list_the_target() {
    let text = text_with(vec![mention()]);
    let found = issues(&text, &field(&["mention"], &["Person"]));
    assert_eq!(
        found,
        [(
            "where/marks".to_owned(),
            RecordProblem::Value(TypeProblem::NotInList)
        )]
    );
}

#[test]
fn another_mark_kind_is_judged_by_the_same_list() {
    let strong = Mark::new(MarkKind::Strong, 0, 2, fs_document::MarkValue::None);
    let text = text_with(vec![strong]);
    assert_eq!(issues(&text, &field(&["strong"], &[])), []);
    assert_eq!(issues(&text, &field(&["mention"], &[])).len(), 1);
}

#[test]
fn a_second_paragraph_or_an_unknown_part_is_refused() {
    let name = |s: &str| PartName::parse(s).unwrap();
    let leaf = |s: &str| vec![Piece::Leaf(Written::new(s))];
    let field = field(&[], &[]);
    let path = || FieldPath::field(name("where"));
    let two_lines = WholeValue::new(vec![PartValue::new(name("text"), leaf("a\nb"))]).unwrap();
    let unknown = WholeValue::new(vec![
        PartValue::new(name("text"), leaf("a")),
        PartValue::new(name("html"), leaf("<b>")),
    ])
    .unwrap();
    for value in [two_lines, unknown] {
        let edit = WholeEdit::set(path(), ValueKindName::inline_text(), value);
        assert!(edit.check(&field, &TextKinds::new()).is_err());
    }
}

#[test]
fn clearing_a_required_text_is_refused_like_any_field() {
    let path = FieldPath::field(PartName::parse("where").unwrap());
    let clear = WholeEdit::clear(path, ValueKindName::inline_text());
    assert!(
        clear
            .check(&field(&[], &[]).required(), &TextKinds::new())
            .is_err()
    );
    assert!(clear.check(&field(&[], &[]), &TextKinds::new()).is_ok());
}
