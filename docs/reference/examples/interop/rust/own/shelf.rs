use std::fmt;

pub const MOST: u32 = 7;

#[derive(Debug, Clone)]
pub struct Spot { pub x: f64, pub y: f64, pub label: Option<String> }

#[derive(Debug, Clone)]
pub enum Form { Empty, Circle(f64), Box { wide: f64, high: f64 } }

#[derive(Debug)]
pub enum BadBook { Empty, TooLong(usize) }
impl fmt::Display for BadBook {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BadBook::Empty => write!(to, "a book needs a title"),
            BadBook::TooLong(size) => write!(to, "{size} letters is too long"),
        }
    }
}
impl std::error::Error for BadBook {}

/// A book on the shelf. Its fields are private, so it stays in Rust.
pub struct Book { title: String, pub pages: u32 }
impl Book {
    pub fn new(title: &str, pages: u32) -> Result<Book, BadBook> {
        if title.is_empty() { return Err(BadBook::Empty) }
        if title.len() > 40 { return Err(BadBook::TooLong(title.len())) }
        Ok(Book { title: title.into(), pages })
    }
    pub fn title(&self) -> &str { &self.title }
    pub fn add_pages(&mut self, more: u32) { self.pages += more }
    pub fn into_title(self) -> String { self.title }
}
impl fmt::Display for Book {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result { write!(to, "{} ({} pages)", self.title, self.pages) }
}

pub fn turned(at: Spot) -> Spot { Spot { x: at.y, y: at.x, label: at.label } }
pub fn area(of: Form) -> f64 {
    match of { Form::Empty => 0.0, Form::Circle(r) => r * r * 3.0, Form::Box { wide, high } => wide * high }
}
pub fn initials(text: &str) -> Vec<String> {
    text.split_whitespace()
        .filter_map(|word| word.chars().next())
        .map(|letter| letter.to_uppercase().collect())
        .collect()
}
pub fn first_letter(text: &str) -> Option<char> { text.chars().next() }
pub fn halves(text: &str) -> (String, String) {
    let (left, right) = text.split_at(text.len() / 2);
    (left.into(), right.into())
}
pub fn give_up(why: &str) -> i32 { panic!("it is {why}") }
pub async fn later(number: u32) -> u32 { number * 2 }
pub fn largest<T: PartialOrd + Copy>(of: &[T]) -> T { of.iter().copied().fold(of[0], |a, b| if b > a { b } else { a }) }
pub fn largest_whole(of: &[i64]) -> i64 { largest(of) }
