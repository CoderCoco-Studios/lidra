//! The types that a generic function of another language is called with. All others go
//! through it closed.

use crate::compiler::check::typed::Type;

pub const KINDS: [&str; 13] = ["closed", "Bool", "Int", "Int8", "Int16", "Int32", "UInt8", "UInt16", "UInt32", "UInt64", "Float", "Float32", "Text"];

/// Which of these a type is.
// @spec GO-019
pub fn kind_of(of: &Type) -> &'static str {
    let name = match of {
        Type::Bool => "Bool",
        Type::Text => "Text",
        Type::Num(num) => num.name(),
        _ => "closed",
    };
    KINDS.into_iter().find(|kind| *kind == name).unwrap_or("closed")
}

/// The place of a kind among them all.
pub fn at_of(kind: &str) -> u64 {
    KINDS.iter().position(|known| *known == kind).unwrap_or_default() as u64
}
