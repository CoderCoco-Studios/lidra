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

pub fn put_order(out: &mut Out, it: &crate::Order) {
    lidra::put_list(out, &it.lines, put_line);
    lidra::put_option(out, it.code.as_ref(), lidra::put_text);
}

pub fn take_order(from: &mut In) -> crate::Order {
    crate::Order { lines: lidra::take_list(from, take_line), code: lidra::take_option(from, lidra::take_text) }
}

pub fn put_no_such_code(out: &mut Out, it: &crate::NoSuchCode) {
    let _ = (&out, it);
    lidra::put_text(out, &it.code);
}

pub fn take_no_such_code(from: &mut In) -> crate::NoSuchCode {
    crate::NoSuchCode::with(lidra::take_text(from), crate::NoSuchCode::new(lidra::take_text(from)))
}
