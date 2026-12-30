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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Order {
    pub lines: Vec<Line>,
    pub code: Option<String>,
}

/// No offer has the code {code}.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NoSuchCode {
    pub code: String,
    said: String,
}

impl NoSuchCode {
    pub fn new(code: String) -> NoSuchCode {
        let said = format!("No offer has the code {code}.");
        NoSuchCode { code, said }
    }

    /// One with the words that the library gave.
    pub(crate) fn with(said: String, mut made: NoSuchCode) -> NoSuchCode {
        made.said = said;
        made
    }
}

impl std::fmt::Display for NoSuchCode {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        to.write_str(&self.said)
    }
}

impl std::error::Error for NoSuchCode {}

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
/// - [`NoSuchCode`]: No offer has the code {code}.
#[track_caller]
pub fn total(order: &Order) -> Result<String, NoSuchCode> {
    let mut whole = lidra::Out::default();
    let out = &mut whole;
    kinds::put_order(out, order);
    let from = &mut lidra::run(0, whole, &mut []).map_err(|mut from| {
        from.count();
        kinds::take_no_such_code(&mut from)
    })?;
    Ok(lidra::take_text(from))
}

/// Work out what an order costs.
///
/// # Inputs
///
/// - `rate`: `None` leaves it out
#[track_caller]
pub fn in_cents(amount: i64, rate: Option<i64>) -> i64 {
    let mut whole = lidra::Out::default();
    let out = &mut whole;
    lidra::put_i64(out, &amount);
    out.flag(rate.is_some());
    if let Some(rate) = rate {
        lidra::put_i64(out, &rate);
    }
    let from = &mut lidra::sure(1, whole, &mut []);
    lidra::take_i64(from)
}

/// Work out what an order costs.
#[track_caller]
pub fn keep_those(lines: &[Line], mut pick: impl FnMut(Line) -> bool) -> Vec<Line> {
    let mut whole = lidra::Out::default();
    let out = &mut whole;
    lidra::put_list(out, lines, kinds::put_line);
    out.count(0);
    let from = &mut lidra::sure(2, whole, &mut [
        &mut |from: &mut lidra::In| {
            let _ = &from;
            let it = pick(kinds::take_line(from));
            lidra::gives(|out| lidra::put_bool(out, &it))
        },
    ]);
    lidra::take_list(from, kinds::take_line)
}
