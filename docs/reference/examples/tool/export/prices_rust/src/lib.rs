//! Prices 0.1.0. Work out what an order costs.

#![allow(clippy::all)]

mod kinds;
mod lidra;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Line {
    pub name: String,
    /// a Decimal such as 2.50
    pub price: String,
    pub count: i64,
}

/// An order has one line or more.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NoLines {
    said: String,
}

impl NoLines {
    pub fn new() -> NoLines {
        let said = format!("An order has one line or more.");
        NoLines { said }
    }

    /// One with the words that the library gave.
    pub(crate) fn with(said: String, mut made: NoLines) -> NoLines {
        made.said = said;
        made
    }
}

impl std::fmt::Display for NoLines {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        to.write_str(&self.said)
    }
}

impl std::error::Error for NoLines {}

/// Work out what an order costs.
///
/// rule never\_negative: A total is never below zero.
///
/// # Result
///
/// a Decimal such as 2.50
///
/// # Errors
///
/// - [`NoLines`]: An order has one line or more.
#[track_caller]
pub fn total(lines: &[Line]) -> Result<String, NoLines> {
    let mut whole = lidra::Out::default();
    let out = &mut whole;
    lidra::put_list(out, lines, kinds::put_line);
    let from = &mut lidra::run(0, whole, &mut []).map_err(|mut from| {
        from.count();
        kinds::take_no_lines(&mut from)
    })?;
    Ok(lidra::take_text(from))
}
