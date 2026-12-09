//! The shared words of a mention, `mention.hidden` and `mention.gone`: the common set of the text module.
//!
//! Pattern: Value Object over data – the words are lines of `texts/<language>.mf2` (the one place they are written, packed
//! by `pack-texts`); this object reads what the host hands in and builds the answer a text library asks for. The shipped
//! words that `fs-document` carries as a fallback are replaced by these (define once, refer).

use fs_document::NobodySees;
use fs_types::{BasicValue, CheckedName, Language, Line, Text};

use crate::WordKey;

/// Pattern: Value Object – the generic words for a target the reader may not see and for a deleted one, in every language
/// of the sources. The English one is also the untagged value.
#[derive(Clone, Debug)]
pub struct SharedWords {
    hidden: Line,
    gone: Line,
}

/// The value of `key` in one MF2 source (`id = text` at the start of a line); `None` = no such word or no usable text.
fn value_of(source: &str, key: &WordKey) -> Option<Text> {
    let prefix = format!("{} = ", key.as_str());
    source
        .lines()
        .find_map(|line| line.strip_prefix(prefix.as_str()))
        .and_then(|text| Text::parse(text.trim()).ok())
}

impl SharedWords {
    /// Read the words of `(language, text of its MF2 file)` pairs. A language that lacks a word adds none for it.
    #[must_use]
    pub fn read(sources: &[(Language, &str)]) -> Self {
        let mut words = Self {
            hidden: Line::default(),
            gone: Line::default(),
        };
        for (language, source) in sources {
            for (key, line) in [
                (WordKey::hidden(), &mut words.hidden),
                (WordKey::gone(), &mut words.gone),
            ] {
                let Some(text) = value_of(source, &key) else {
                    continue;
                };
                if Language::parse("en").as_ref() == Ok(language) {
                    line.set(None, text.clone());
                }
                line.set(Some(language.clone()), text);
            }
        }
        words
    }

    /// The word for a target the reader may not see.
    #[must_use]
    pub fn hidden(&self) -> &Line {
        &self.hidden
    }

    /// The word for a deleted target.
    #[must_use]
    pub fn gone(&self) -> &Line {
        &self.gone
    }

    /// What a text library is handed to draw a text for a reader who is shown no target.
    #[must_use]
    pub fn names(&self) -> NobodySees {
        NobodySees::with(self.hidden.clone(), self.gone.clone())
    }
}
