use std::cmp::Ordering;
use std::error::Error;

/// Counts the words it was shown. It stays in Rust.
pub struct Counter { seen: u32 }
impl Counter {
    pub fn new() -> Counter { Counter { seen: 0 } }
    pub fn seen(&self) -> u32 { self.seen }

    /// The function cannot give an error here.
    pub fn each(&mut self, text: &str, by: impl Fn(&str) -> String) -> String {
        let mut made = Vec::new();
        for word in text.split(' ') { self.seen += 1; made.push(by(word)) }
        made.join(" ")
    }

    /// Here it can, and the error is let through.
    pub fn each_checked(&mut self, text: &str, by: impl Fn(&str) -> Result<String, Box<dyn Error>>) -> Result<String, Box<dyn Error>> {
        let mut made = Vec::new();
        for word in text.split(' ') { self.seen += 1; made.push(by(word)?) }
        Ok(made.join(" "))
    }
}

pub fn sorted(mut words: Vec<String>, by: impl Fn(&str, &str) -> Ordering) -> Vec<String> {
    words.sort_by(|a, b| by(a, b));
    words
}
