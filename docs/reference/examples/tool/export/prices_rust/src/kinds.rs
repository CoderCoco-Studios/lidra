//! How each type is written and read.

#![allow(dead_code)]

use crate::lidra::{self, In, Out};

pub fn put_line(out: &mut Out, it: &crate::Line) {
    lidra::put_text(out, &it.name);
    lidra::put_text(out, &it.price);
    lidra::put_i64(out, &it.count);
}

pub fn take_line(from: &mut In) -> crate::Line {
    crate::Line { name: lidra::take_text(from), price: lidra::take_text(from), count: lidra::take_i64(from) }
}

pub fn put_no_lines(out: &mut Out, it: &crate::NoLines) {
    let _ = (&out, it);
}

pub fn take_no_lines(from: &mut In) -> crate::NoLines {
    crate::NoLines::with(lidra::take_text(from), crate::NoLines::new())
}
