//! The shared words of a mention, `mention.hidden` and `mention.gone`: the common set of the text module.
//!
//! Pattern: Value Object – the two generic words as `Line`s (all languages inside); the host builds them from its one text
//! catalog by the names `mention.hidden` and `mention.gone` (`generic_hidden`, `generic_gone`) and hands them in. Nothing is
//! parsed here, no language is fixed here (define once, refer). They replace the fallback words that `fs-document` carries.

use fs_document::NobodySees;
use fs_types::Line;

/// Pattern: Value Object – the generic words for a target the reader may not see and for a deleted one, in every language
/// the host has.
#[derive(Clone, Debug)]
pub struct SharedWords {
    hidden: Line,
    gone: Line,
}

impl SharedWords {
    /// The words as the host built them from its text catalog.
    #[must_use]
    pub fn new(hidden: Line, gone: Line) -> Self {
        Self { hidden, gone }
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
