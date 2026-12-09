//! The words by which a mention is written (`@place:city:Ham`), read from the modules that own the kinds.
//!
//! Pattern: Registry – a module declares its word as DATA in `commands.json`
//! (`kinds[].mention = { "word": "place", "filter": "locationTypes", "aliases": ["maps"], "hidden": "mention.hidden.location",
//! "gone": "mention.gone.location" }`); a new module adds its word by data, no code here changes. The kind of the word is the
//! `object` of the same `kinds[]` entry. The catalog is the one place that knows the words (define once).

use fs_types::{CheckedName, KindKey, PartName, TypeProblem, ValueKindName};
use serde_json::Value;

/// Why a declared word is refused. Each a value of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MentionWordProblem {
    /// The text is no JSON or `kinds` is no list.
    Shape,
    /// A field of `mention` is no text, or the entry has no `word`.
    NotText(&'static str),
    /// A word, alias, filter or kind name has not the form of its name.
    BadName(TypeProblem),
    /// The `kinds[]` entry with a `mention` names no `object`: the word would not say what it points to.
    NoObject,
    /// The word or alias is already the word of another kind.
    Taken(KindKey),
}

/// Pattern: Value Object – the key of a word of the shared set (`mention.hidden`, `mention.gone.location`): lower case
/// letters, digits and `-`, in parts separated by `.`, no empty part.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WordKey(String);

/// The longest key, in bytes.
const WORD_KEY_MAX: usize = 96;

impl WordKey {
    /// The generic word for a target the reader may not see.
    ///
    /// # Panics
    /// Never: the key has its form (tested).
    #[must_use]
    pub fn hidden() -> Self {
        Self::parse("mention.hidden").expect("a word key")
    }

    /// The generic word for a deleted target.
    ///
    /// # Panics
    /// Never: the key has its form (tested).
    #[must_use]
    pub fn gone() -> Self {
        Self::parse("mention.gone").expect("a word key")
    }
}

impl CheckedName for WordKey {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > WORD_KEY_MAX {
            return Err(TypeProblem::TooLong);
        }
        let part = |p: &str| {
            p.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        if text.split('.').all(part) {
            Ok(Self(text.to_owned()))
        } else {
            Err(TypeProblem::Character)
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for WordKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object – the mention word of one kind: what is typed after `@`, the filter field of the owner, the
/// aliases, and the owner's own words for a hidden and a deleted target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionWord {
    word: KindKey,
    kind: ValueKindName,
    filter: Option<PartName>,
    aliases: Vec<KindKey>,
    hidden: Option<WordKey>,
    gone: Option<WordKey>,
}

fn text_at<'a>(entry: &'a Value, key: &'static str) -> Result<Option<&'a str>, MentionWordProblem> {
    match entry.get(key) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(MentionWordProblem::NotText(key)),
    }
}

fn name<N: CheckedName>(text: &str) -> Result<N, MentionWordProblem> {
    N::parse(text).map_err(MentionWordProblem::BadName)
}

impl MentionWord {
    /// The word of the kind `kind`, with nothing else declared.
    #[must_use]
    pub fn new(word: KindKey, kind: ValueKindName) -> Self {
        Self {
            word,
            kind,
            filter: None,
            aliases: Vec::new(),
            hidden: None,
            gone: None,
        }
    }

    /// Read the `mention` of one `kinds[]` entry; `None` = the kind declares no word.
    fn read(entry: &Value) -> Result<Option<Self>, MentionWordProblem> {
        let Some(mention) = entry.get("mention") else {
            return Ok(None);
        };
        let word = text_at(mention, "word")?.ok_or(MentionWordProblem::NotText("word"))?;
        let object = text_at(entry, "object")?.ok_or(MentionWordProblem::NoObject)?;
        let kind = fs_types::KindName::parse(object).and_then(|k| ValueKindName::whole(&k));
        let mut read = Self::new(name(word)?, kind.map_err(MentionWordProblem::BadName)?);
        read.filter = text_at(mention, "filter")?.map(name).transpose()?;
        read.hidden = text_at(mention, "hidden")?.map(name).transpose()?;
        read.gone = text_at(mention, "gone")?.map(name).transpose()?;
        for alias in mention
            .get("aliases")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let alias = alias
                .as_str()
                .ok_or(MentionWordProblem::NotText("aliases"))?;
            read.aliases.push(name(alias)?);
        }
        Ok(Some(read))
    }

    /// What is typed after `@`.
    #[must_use]
    pub fn word(&self) -> &KindKey {
        &self.word
    }

    /// The kind of record the word points to.
    #[must_use]
    pub fn kind(&self) -> &ValueKindName {
        &self.kind
    }

    /// The field of the owner that the second step of `@word:filter:` narrows by, if the owner declares one.
    #[must_use]
    pub fn filter(&self) -> Option<&PartName> {
        self.filter.as_ref()
    }

    /// Other words that are accepted for the same kind.
    #[must_use]
    pub fn aliases(&self) -> &[KindKey] {
        &self.aliases
    }

    /// The owner's word for a hidden target; the generic one when the owner declares none.
    #[must_use]
    pub fn hidden(&self) -> WordKey {
        self.hidden.clone().unwrap_or_else(WordKey::hidden)
    }

    /// The owner's word for a deleted target; the generic one when the owner declares none.
    #[must_use]
    pub fn gone(&self) -> WordKey {
        self.gone.clone().unwrap_or_else(WordKey::gone)
    }

    fn answers_to(&self, word: &KindKey) -> bool {
        &self.word == word || self.aliases.contains(word)
    }
}

/// Pattern: Registry – every mention word of the installed modules. A word or alias belongs to one kind only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MentionWords {
    words: Vec<MentionWord>,
}

impl MentionWords {
    /// No word yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add one word.
    ///
    /// # Errors
    /// `Taken`: the word or an alias is already the word of another kind (the catalog is not changed then).
    pub fn add(&mut self, word: MentionWord) -> Result<(), MentionWordProblem> {
        for own in std::iter::once(&word.word).chain(&word.aliases) {
            if self.words.iter().any(|w| w.answers_to(own)) {
                return Err(MentionWordProblem::Taken(own.clone()));
            }
        }
        self.words.push(word);
        Ok(())
    }

    /// Add the words of one module: reads `kinds[].mention` of the text of its `commands.json`. A kind without `mention`
    /// adds nothing; unknown fields are ignored. All or none.
    ///
    /// # Errors
    /// The text is not the shape described at the top, or a word is `Taken`.
    pub fn add_declaration(&mut self, commands_json: &str) -> Result<(), MentionWordProblem> {
        let root: Value =
            serde_json::from_str(commands_json).map_err(|_| MentionWordProblem::Shape)?;
        let kinds = match root.get("kinds") {
            None => return Ok(()),
            Some(Value::Array(list)) => list,
            Some(_) => return Err(MentionWordProblem::Shape),
        };
        let mut next = self.clone();
        for entry in kinds {
            if let Some(word) = MentionWord::read(entry)? {
                next.add(word)?;
            }
        }
        *self = next;
        Ok(())
    }

    /// The word typed by a person (the word itself or an alias).
    #[must_use]
    pub fn resolve(&self, typed: &KindKey) -> Option<&MentionWord> {
        self.words.iter().find(|w| w.answers_to(typed))
    }

    /// The word of the kind of record `kind`.
    #[must_use]
    pub fn of_kind(&self, kind: &ValueKindName) -> Option<&MentionWord> {
        self.words.iter().find(|w| &w.kind == kind)
    }

    /// The words, in the order added.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &MentionWord> {
        self.words.iter()
    }

    /// The word key for a hidden target, chosen by the kind STORED in the mention (never by asking whether the target
    /// exists, so hidden and unknown give the same word): the owner's, else the generic one.
    #[must_use]
    pub fn hidden_for(&self, kind: &ValueKindName) -> WordKey {
        self.of_kind(kind)
            .map_or_else(WordKey::hidden, MentionWord::hidden)
    }

    /// The word key for a deleted target, by the stored kind: the owner's, else the generic one.
    #[must_use]
    pub fn gone_for(&self, kind: &ValueKindName) -> WordKey {
        self.of_kind(kind)
            .map_or_else(WordKey::gone, MentionWord::gone)
    }
}
