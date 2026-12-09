//! The declared types of the text module: `Document` and `Page` (`ActivityStreams` 2 `Document`, `Page`).
//!
//! Pattern: Registry entry (`DescribesType`) – each type is the owner's one description; others ask the owner, they never
//! copy it. Declared only: the commands on them (create, edit, move, delete) and the body (blocks of `fs-document`) come
//! with WR-1. The file `catalog/types.bin` is `type_registry().catalog_file()`. Append only.

use fs_types::{BasicType, DescribesType, FieldDescription, TypeDescription, TypeRegistry};

/// The name of the type of a document.
pub const DOCUMENT: &str = "Document";

/// The name of the type of a page of a wiki.
pub const PAGE: &str = "Page";

/// The module that owns them (ADR 0050).
pub const PROGRAM: &str = "fs-text";

fn field(name: &str, basic: BasicType) -> FieldDescription {
    FieldDescription::new(name, basic).label(&format!("text.{name}"))
}

/// A document: a text with a name and a summary (`name`, `summary` of AS2).
pub struct DocumentType;

impl DescribesType for DocumentType {
    fn describe() -> TypeDescription {
        TypeDescription::new(
            DOCUMENT,
            PROGRAM,
            "ActivityStreams 2.0 Document",
            "text.document",
        )
        .field(field("name", BasicType::Text).required())
        .field(field("summary", BasicType::InlineText))
    }
}

/// A page of a wiki: a name and the document that holds its text.
pub struct PageType;

impl DescribesType for PageType {
    fn describe() -> TypeDescription {
        TypeDescription::new(PAGE, PROGRAM, "ActivityStreams 2.0 Page", "text.page")
            .field(field("name", BasicType::Text).required())
            .field(field("document", BasicType::Reference).target(DOCUMENT))
    }
}

/// The types this module owns.
///
/// # Panics
/// Never in practice: the descriptions validate (a test holds it).
#[must_use]
pub fn type_registry() -> TypeRegistry {
    let mut registry = TypeRegistry::new();
    registry
        .register::<DocumentType>()
        .expect("the description of the document validates");
    registry
        .register::<PageType>()
        .expect("the description of the page validates");
    registry
}
