//! Shapes 0.1.0. Show how each kind of value looks in another language.

#![allow(clippy::all)]

mod kinds;
mod lidra;

/// An address, so that no other text is taken for one.
///
/// rule has\_at: An address has an @ in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Email(pub String);

impl Email {
    /// Makes one that keeps its rule. Every call that is given one checks the rule again.
    pub fn new(value: String) -> Result<Email, EmailHasAt> {
        let made = Email(value);
        let mut out = lidra::Out::default();
        kinds::put_email(&mut out, &made);
        lidra::run(3, out, &mut []).map(|_| made).map_err(|mut from| {
            from.count();
            kinds::take_email_has_at(&mut from)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Green,
    Blue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Nowhere,
    Circle {
        at: Point,
        size: f64,
    },
    Path {
        points: Vec<Point>,
        kind: Color,
    },
}

/// rule in\_order: A span ends after it starts.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub first: i64,
    pub last: i64,
}

impl Span {
    /// Makes one that keeps its rule. Every call that is given one checks the rule again.
    pub fn new(first: i64, last: i64) -> Result<Span, SpanInOrder> {
        let made = Span { first, last };
        let mut out = lidra::Out::default();
        kinds::put_span(&mut out, &made);
        lidra::run(7, out, &mut []).map(|_| made).map_err(|mut from| {
            from.count();
            kinds::take_span_in_order(&mut from)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Json {
    Null,
    Flag {
        on: bool,
    },
    Number {
        /// a Decimal such as 2.50
        value: String,
    },
    Words {
        text: String,
    },
    Items {
        items: Vec<Json>,
    },
    Fields {
        /// each key with its value
        fields: Vec<(String, Json)>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub yes: bool,
    pub whole: i64,
    pub small: i32,
    pub byte: u8,
    pub large: u64,
    pub near: f64,
    pub single: f32,
    /// a Decimal such as 2.50
    pub exact: String,
    pub words: String,
    pub raw: Vec<u8>,
    pub email: Email,
    pub color: Color,
    pub shape: Shape,
    pub span: Option<Span>,
    pub names: Vec<String>,
    /// each key with its value
    pub ages: Vec<(String, i64)>,
    /// each value once
    pub colors: Vec<Color>,
    /// a date such as 2027-01-05
    pub day: String,
    /// a time such as 2027-01-05T09:30:00Z
    pub at: String,
    /// a time such as 09:30:00
    pub noon: String,
    /// a Duration in seconds, such as 90 or 0.5
    pub long: String,
    pub weekday: Weekday,
    pub data: Json,
}

/// The point is {by} too far out.
#[derive(Clone, Debug, PartialEq)]
pub struct TooFar {
    pub point: Point,
    pub by: f64,
    said: String,
}

impl TooFar {
    pub fn new(point: Point, by: f64) -> TooFar {
        let said = format!("The point is {by} too far out.");
        TooFar { point, by, said }
    }

    /// One with the words that the library gave.
    pub(crate) fn with(said: String, mut made: TooFar) -> TooFar {
        made.said = said;
        made
    }
}

impl std::fmt::Display for TooFar {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        to.write_str(&self.said)
    }
}

impl std::error::Error for TooFar {}

/// An address has an @ in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EmailHasAt {
    said: String,
}

impl EmailHasAt {
    pub fn new() -> EmailHasAt {
        let said = format!("An address has an @ in it.");
        EmailHasAt { said }
    }

    /// One with the words that the library gave.
    pub(crate) fn with(said: String, mut made: EmailHasAt) -> EmailHasAt {
        made.said = said;
        made
    }
}

impl std::fmt::Display for EmailHasAt {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        to.write_str(&self.said)
    }
}

impl std::error::Error for EmailHasAt {}

/// A span ends after it starts.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SpanInOrder {
    said: String,
}

impl SpanInOrder {
    pub fn new() -> SpanInOrder {
        let said = format!("A span ends after it starts.");
        SpanInOrder { said }
    }

    /// One with the words that the library gave.
    pub(crate) fn with(said: String, mut made: SpanInOrder) -> SpanInOrder {
        made.said = said;
        made
    }
}

impl std::fmt::Display for SpanInOrder {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        to.write_str(&self.said)
    }
}

impl std::error::Error for SpanInOrder {}

/// Every error that this can end with.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SameError {
    EmailHasAt(EmailHasAt),
    SpanInOrder(SpanInOrder),
}

impl std::fmt::Display for SameError {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            SameError::EmailHasAt(it) => it.fmt(to),
            SameError::SpanInOrder(it) => it.fmt(to),
        }
    }
}

impl std::error::Error for SameError {}

impl From<EmailHasAt> for SameError {
    fn from(it: EmailHasAt) -> SameError {
        SameError::EmailHasAt(it)
    }
}

impl From<SpanInOrder> for SameError {
    fn from(it: SpanInOrder) -> SameError {
        SameError::SpanInOrder(it)
    }
}

/// Show how each kind of value looks in another language.
///
/// # Errors
///
/// - [`EmailHasAt`]: An address has an @ in it.
/// - [`SpanInOrder`]: A span ends after it starts.
#[track_caller]
pub fn same(sample: &Sample) -> Result<Sample, SameError> {
    let mut whole = lidra::Out::default();
    let out = &mut whole;
    kinds::put_sample(out, sample);
    let from = &mut lidra::run(0, whole, &mut []).map_err(|mut from| match from.count() {
        1 => SameError::EmailHasAt(kinds::take_email_has_at(&mut from)),
        _ => SameError::SpanInOrder(kinds::take_span_in_order(&mut from)),
    })?;
    Ok(kinds::take_sample(from))
}

/// Show how each kind of value looks in another language.
///
/// # Errors
///
/// - [`EmailHasAt`]: An address has an @ in it.
#[track_caller]
pub fn mail(address: &Email) -> Result<String, EmailHasAt> {
    let mut whole = lidra::Out::default();
    let out = &mut whole;
    kinds::put_email(out, address);
    let from = &mut lidra::run(1, whole, &mut []).map_err(|mut from| {
        from.count();
        kinds::take_email_has_at(&mut from)
    })?;
    Ok(lidra::take_text(from))
}

/// Show how each kind of value looks in another language.
///
/// # Inputs
///
/// - `from_`: `None` leaves it out
///
/// # Errors
///
/// - [`TooFar`]: The point is {by} too far out.
#[track_caller]
pub fn farthest(points: &[Point], from_: Option<&Point>) -> Result<Option<Point>, TooFar> {
    let mut whole = lidra::Out::default();
    let out = &mut whole;
    lidra::put_list(out, points, kinds::put_point);
    out.flag(from_.is_some());
    if let Some(from_) = from_ {
        kinds::put_point(out, from_);
    }
    let from = &mut lidra::run(2, whole, &mut []).map_err(|mut from| {
        from.count();
        kinds::take_too_far(&mut from)
    })?;
    Ok(lidra::take_option(from, kinds::take_point))
}

pub static ORIGIN: std::sync::LazyLock<Point> = std::sync::LazyLock::new(|| lidra::held(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], kinds::take_point));

pub const MOST: i64 = 100;
