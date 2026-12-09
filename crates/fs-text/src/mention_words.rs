//! The words by which a mention is written (`@place:city:Ham`), read from the modules that own the kinds.
//!
//! Pattern: Registry – a module declares its word as DATA in `commands.json`
//! (`kinds[].mention = { "word": "place", "filter": "locationTypes", "aliases": ["maps"], "hidden": "mention.hidden.location",
//! "gone": "mention.gone.location" }`); a new module adds its word by data, no code here changes. The kind of the word is the
//! `object` of the same `kinds[]` entry. The catalog is the one place that knows the words (define once).

use fs_types::{CheckedName, KindKey, ObjectName, PartName, TypeProblem, ValueKindName};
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
    /// The kind already has a word (one word per kind, whatever the install order).
    KindTaken(ValueKindName),
    /// An alias is the module's own word.
    AliasIsWord(KindKey),
    /// An alias is given twice.
    AliasTwice(KindKey),
}

/// The generic word for a target the reader may not see.
///
/// # Panics
/// Never: the name has its form (tested).
#[must_use]
pub fn generic_hidden() -> ObjectName {
    ObjectName::parse("mention.hidden").expect("an object name")
}

/// The generic word for a deleted target.
///
/// # Panics
/// Never: the name has its form (tested).
#[must_use]
pub fn generic_gone() -> ObjectName {
    ObjectName::parse("mention.gone").expect("an object name")
}

/// Pattern: Value Object – the mention word of one kind: what is typed after `@`, the filter field of the owner, the
/// aliases, and the owner's own words for a hidden and a deleted target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionWord {
    word: KindKey,
    kind: ValueKindName,
    filter: Option<PartName>,
    aliases: Vec<KindKey>,
    hidden: Option<ObjectName>,
    gone: Option<ObjectName>,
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
        let aliases = match mention.get("aliases") {
            None => &[][..],
            Some(Value::Array(list)) => list,
            Some(_) => return Err(MentionWordProblem::NotText("aliases")),
        };
        for alias in aliases {
            let alias: KindKey = name(
                alias
                    .as_str()
                    .ok_or(MentionWordProblem::NotText("aliases"))?,
            )?;
            if alias == read.word {
                return Err(MentionWordProblem::AliasIsWord(alias));
            }
            if read.aliases.contains(&alias) {
                return Err(MentionWordProblem::AliasTwice(alias));
            }
            read.aliases.push(alias);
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
    pub fn hidden(&self) -> ObjectName {
        self.hidden.clone().unwrap_or_else(generic_hidden)
    }

    /// The owner's word for a deleted target; the generic one when the owner declares none.
    #[must_use]
    pub fn gone(&self) -> ObjectName {
        self.gone.clone().unwrap_or_else(generic_gone)
    }

    fn answers_to(&self, word: &KindKey) -> bool {
        &self.word == word || self.aliases.contains(word)
    }
}

/// Pattern: Registry – every mention word of the installed modules. A word or alias belongs to one kind only, and a kind has one word.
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
    /// `KindTaken`: the kind has a word already; `Taken`: the word or an alias is already the word of another kind
    /// (the catalog is not changed then).
    pub fn add(&mut self, word: MentionWord) -> Result<(), MentionWordProblem> {
        if self.of_kind(&word.kind).is_some() {
            return Err(MentionWordProblem::KindTaken(word.kind));
        }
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
    pub fn hidden_for(&self, kind: &ValueKindName) -> ObjectName {
        self.of_kind(kind)
            .map_or_else(generic_hidden, MentionWord::hidden)
    }

    /// The word key for a deleted target, by the stored kind: the owner's, else the generic one.
    #[must_use]
    pub fn gone_for(&self, kind: &ValueKindName) -> ObjectName {
        self.of_kind(kind)
            .map_or_else(generic_gone, MentionWord::gone)
    }
}
