//! The value kind `InlineText`: one paragraph, parts `text` and `marks`.
//!
//! Pattern: Strategy (`ValueKind` + `ChecksWhole`) – what a mark or a mention may be is data of the FIELD that holds the
//! text (`FieldDescription::marks`, `::targets`); this kind holds no list of its own. The reading and writing of the parts
//! is the text model's (`InlineText::from_whole` / `to_whole`): no second mapping here.

use fs_document::{Inline, InlineText};
use fs_types::{
    BasicType, Canonical, CheckedName, ChecksWhole, Count, FieldDescription, KindName, Part,
    PartName, RecordIssue, RecordProblem, StandardName, TypeProblem, ValueKind, ValueKindName,
    WholeValue, Written,
};

/// The part that holds the text, with the alternative texts of the mentions.
const TEXT: &str = "text";
/// The part that holds the marks, each a whole of the kind [`MARK`].
const MARKS: &str = "marks";
/// The kind of one mark (kind word, range, and what the kind needs).
const MARK: &str = "TextMark";
/// What the kind is a kind of (the same words as the basic word `inlineText`).
const STANDARD: &str = "ActivityStreams 2.0 content and tag";

/// Pattern: Strategy – the whole `InlineText` as a value kind, checked against the field that holds it.
#[derive(Clone, Debug)]
pub struct InlineTextKind {
    name: ValueKindName,
    standard: StandardName,
    parts: Vec<Part>,
}

impl Default for InlineTextKind {
    fn default() -> Self {
        Self::new()
    }
}

impl InlineTextKind {
    /// The kind, its parts parsed once.
    ///
    /// # Panics
    /// Never in practice: the words are fixed and have the form of their names (a test holds it).
    #[must_use]
    pub fn new() -> Self {
        Self::build().expect("the words of InlineText have the form of their names")
    }

    fn build() -> Result<Self, TypeProblem> {
        let text = ValueKindName::basic(BasicType::Text).ok_or(TypeProblem::NotInList)?;
        let mark = ValueKindName::whole(&KindName::parse(MARK)?)?;
        let one = Count {
            min: 1,
            max: Some(1),
        };
        let any = Count { min: 0, max: None };
        Ok(Self {
            name: ValueKindName::inline_text(),
            standard: StandardName::parse(STANDARD)?,
            parts: vec![
                Part::inline(PartName::parse(TEXT)?, text, one)?,
                Part::inline(PartName::parse(MARKS)?, mark, any)?,
            ],
        })
    }
}

impl ValueKind for InlineTextKind {
    fn name(&self) -> &ValueKindName {
        &self.name
    }

    fn standard(&self) -> &StandardName {
        &self.standard
    }

    fn parts(&self) -> &[Part] {
        &self.parts
    }

    fn check(&self, _written: &Written) -> Result<Canonical, TypeProblem> {
        Err(TypeProblem::NotALeaf)
    }
}

impl ChecksWhole for InlineTextKind {
    fn check_whole(
        &self,
        value: &WholeValue,
        field: &FieldDescription,
    ) -> Result<WholeValue, Vec<RecordIssue>> {
        let at = |part: &str, index, problem| {
            vec![RecordIssue::new(
                &format!("{}/{part}", field.name),
                index,
                problem,
            )]
        };
        // the text model refuses a shape, a line break, an unknown mark, overlapping or two main mentions
        let text =
            InlineText::from_whole(value).map_err(|_| at(TEXT, 0, RecordProblem::WrongType))?;
        let refused = |index, problem| at(MARKS, index, RecordProblem::Value(problem));
        for (index, mark) in text.marks().iter().enumerate() {
            field
                .marks
                .admit(&mark.kind.mark_name())
                .map_err(|p| refused(index, p))?;
            if let Some(mention) = mark.mention_value() {
                field
                    .targets
                    .admit(mention.kind())
                    .map_err(|p| refused(index, p))?;
            }
        }
        Ok(text.to_whole())
    }
}
