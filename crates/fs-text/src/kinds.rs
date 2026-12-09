//! The whole kinds of this module that can check a value, by name.
//!
//! Pattern: Registry – `WholeChecks` of `fs-types`; a name it does not know answers `None` and the edit is refused.

use fs_types::{ChecksWhole, ValueKindName, WholeChecks};

use crate::InlineTextKind;

/// Pattern: Registry – the kinds the text module checks (today `InlineText`). A new whole kind of this module is one more
/// object here; `find` stays as it is.
#[derive(Clone, Debug, Default)]
pub struct TextKinds {
    inline_text: InlineTextKind,
}

impl TextKinds {
    /// The shipped kinds.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl WholeChecks for TextKinds {
    fn find(&self, name: &ValueKindName) -> Option<&dyn ChecksWhole> {
        let known: [&dyn ChecksWhole; 1] = [&self.inline_text];
        known.into_iter().find(|k| k.name() == name)
    }
}
