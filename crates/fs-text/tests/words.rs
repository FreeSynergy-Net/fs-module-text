//! The mention words: read from the declarations of the modules, one kind per word, the shared words from the texts.
//!
//! Pattern: Scenario test.

use fs_document::{Inline, InlineText, Mark, MentionValue, Text};
use fs_text::{MentionWordProblem, MentionWords, SharedWords, WordKey};
use fs_types::{BasicValue, CheckedName, KindKey, Language, RecordAddress, ValueKindName};

const PLACE: &str = r#"{ "kinds": [ { "kind": "place", "sets": [], "object": "Location",
  "mention": { "word": "place", "filter": "locationTypes", "aliases": ["maps"],
               "hidden": "mention.hidden.location", "gone": "mention.gone.location" } } ] }"#;
const PERSON: &str = r#"{ "kinds": [ { "kind": "person", "object": "Person", "mention": { "word": "person" } },
  { "kind": "group", "object": "Group" } ] }"#;

fn key(s: &str) -> KindKey {
    KindKey::parse(s).unwrap()
}

fn kind(s: &str) -> ValueKindName {
    ValueKindName::parse(s).unwrap()
}

fn catalog() -> MentionWords {
    let mut words = MentionWords::new();
    words.add_declaration(PLACE).unwrap();
    words.add_declaration(PERSON).unwrap();
    words
}

#[test]
fn a_word_is_read_from_the_data_of_its_module() {
    let words = catalog();
    let place = words.resolve(&key("place")).unwrap();
    assert_eq!(place.kind(), &kind("Location"));
    assert_eq!(
        place.filter().map(CheckedName::as_str),
        Some("locationTypes")
    );
    // an alias answers for the same kind
    assert_eq!(words.resolve(&key("maps")), Some(place));
    assert_eq!(
        words.iter().len(),
        2,
        "a kind without `mention` adds nothing"
    );
    assert!(words.resolve(&key("group")).is_none());
}

#[test]
fn the_word_for_hidden_and_deleted_follows_the_stored_kind_only() {
    let words = catalog();
    let own = |s: &str| WordKey::parse(s).unwrap();
    assert_eq!(
        words.hidden_for(&kind("Location")),
        own("mention.hidden.location")
    );
    assert_eq!(
        words.gone_for(&kind("Location")),
        own("mention.gone.location")
    );
    // a kind that declares none, and a kind of a module that is not installed: the same generic word
    assert_eq!(words.hidden_for(&kind("Person")), WordKey::hidden());
    assert_eq!(words.hidden_for(&kind("Unknown")), WordKey::hidden());
    assert_eq!(words.gone_for(&kind("Unknown")), WordKey::gone());
}

#[test]
fn a_word_belongs_to_one_kind() {
    let mut words = catalog();
    let again = r#"{ "kinds": [ { "kind": "site", "object": "Site", "mention": { "word": "x", "aliases": ["maps"] } } ] }"#;
    assert_eq!(
        words.add_declaration(again),
        Err(MentionWordProblem::Taken(key("maps")))
    );
    assert_eq!(words, catalog(), "all or none");
}

#[test]
fn a_bad_declaration_is_refused_with_its_reason() {
    let mut words = MentionWords::new();
    let no_object = r#"{ "kinds": [ { "kind": "a", "mention": { "word": "a" } } ] }"#;
    assert_eq!(
        words.add_declaration(no_object),
        Err(MentionWordProblem::NoObject)
    );
    let not_text = r#"{ "kinds": [ { "kind": "a", "object": "A", "mention": { "word": 3 } } ] }"#;
    assert_eq!(
        words.add_declaration(not_text),
        Err(MentionWordProblem::NotText("word"))
    );
    assert_eq!(
        words.add_declaration("nope"),
        Err(MentionWordProblem::Shape)
    );
    let bad_name =
        r#"{ "kinds": [ { "kind": "a", "object": "A", "mention": { "word": "Big" } } ] }"#;
    assert!(matches!(
        words.add_declaration(bad_name),
        Err(MentionWordProblem::BadName(_))
    ));
    assert_eq!(words.iter().len(), 0);
    assert_eq!(words.add_declaration("{}"), Ok(()), "no `kinds` = none");
}

#[test]
fn the_shared_words_come_from_the_texts_of_the_module() {
    let en = include_str!("../../../texts/en.mf2");
    let de = include_str!("../../../texts/de.mf2");
    let lang = |s: &str| Language::parse(s).unwrap();
    let shared = SharedWords::read(&[(lang("en"), en), (lang("de"), de)]);

    // a text with a mention of a target nobody sees, drawn with the module's words (German chain)
    let address = RecordAddress::parse(
        "freesynergy://local/place?id=urn:uuid:0194a3f0-0000-7000-8000-000000000001",
    )
    .unwrap();
    let mut text = InlineText::new(Text::new("in ")).unwrap();
    text.add_mark(Mark::mention(
        3,
        3,
        MentionValue::new(address, kind("Location")).unwrap(),
    ))
    .unwrap();
    let drawn = text.drawn(&shared.names().in_languages(chain("de")));
    assert!(drawn.as_str().contains("verborgen"), "{}", drawn.as_str());
    assert!(shared.hidden().untagged().is_some());
}

fn chain(tag: &str) -> fs_types::LanguageChain {
    fs_types::LanguageChain::new(vec![Language::parse(tag).unwrap()])
}
