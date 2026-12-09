//! `fs-text`: the text module of FreeSynergy. It owns the rules of a text: the value kind `InlineText` that other modules
//! hold inline in their records, the words by which a mention is written, and the declared kinds `Document` and `Page`.
//!
//! Pattern: Strategy – [`InlineTextKind`] is one value kind (`ValueKind`, `ChecksWhole` of `fs-types`) that checks a text
//! against what the FIELD allows; [`TextKinds`] is the registry that finds it by name. The model of the text itself lives
//! in `fs-document` (one text model, no second); this module adds the rules and the catalog around it.
//!
//! Not here: the commands on documents (WR-1), the store, rights (the door of the service), backlinks (they read the
//! link rows of `fs-objects`, which are not there yet), drawing, and any text model of its own.

mod describe;
mod inline_kind;
mod kinds;
mod mention_words;
mod shipped_words;

pub use describe::{DOCUMENT, DocumentType, PAGE, PROGRAM, PageType, type_registry};
pub use inline_kind::InlineTextKind;
pub use kinds::TextKinds;
pub use mention_words::{
    MentionWord, MentionWordProblem, MentionWords, generic_gone, generic_hidden,
};
pub use shipped_words::SharedWords;
