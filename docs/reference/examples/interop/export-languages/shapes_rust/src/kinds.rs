//! How each type is written and read.

#![allow(dead_code)]

use crate::lidra::{self, In, Out};

pub fn put_email(out: &mut Out, it: &crate::Email) {
    lidra::put_text(out, &it.0);
}

pub fn take_email(from: &mut In) -> crate::Email {
    crate::Email(lidra::take_text(from))
}

pub fn put_color(out: &mut Out, it: &crate::Color) {
    match it {
        crate::Color::Red => out.count(0),
        crate::Color::Green => out.count(1),
        crate::Color::Blue => out.count(2),
    }
}

pub fn take_color(from: &mut In) -> crate::Color {
    match from.count() {
        0 => crate::Color::Red,
        1 => crate::Color::Green,
        _ => crate::Color::Blue,
    }
}

pub fn put_point(out: &mut Out, it: &crate::Point) {
    lidra::put_f64(out, &it.x);
    lidra::put_f64(out, &it.y);
}

pub fn take_point(from: &mut In) -> crate::Point {
    crate::Point { x: lidra::take_f64(from), y: lidra::take_f64(from) }
}

pub fn put_shape(out: &mut Out, it: &crate::Shape) {
    match it {
        crate::Shape::Nowhere => out.count(0),
        crate::Shape::Circle { at, size } => {
            out.count(1);
            put_point(out, at);
            lidra::put_f64(out, size);
        }
        crate::Shape::Path { points, kind } => {
            out.count(2);
            lidra::put_list(out, points, put_point);
            put_color(out, kind);
        }
    }
}

pub fn take_shape(from: &mut In) -> crate::Shape {
    match from.count() {
        0 => crate::Shape::Nowhere,
        1 => crate::Shape::Circle { at: take_point(from), size: lidra::take_f64(from) },
        _ => crate::Shape::Path { points: lidra::take_list(from, take_point), kind: take_color(from) },
    }
}

pub fn put_span(out: &mut Out, it: &crate::Span) {
    lidra::put_i64(out, &it.first);
    lidra::put_i64(out, &it.last);
}

pub fn take_span(from: &mut In) -> crate::Span {
    crate::Span { first: lidra::take_i64(from), last: lidra::take_i64(from) }
}

pub fn put_weekday(out: &mut Out, it: &crate::Weekday) {
    match it {
        crate::Weekday::Monday => out.count(0),
        crate::Weekday::Tuesday => out.count(1),
        crate::Weekday::Wednesday => out.count(2),
        crate::Weekday::Thursday => out.count(3),
        crate::Weekday::Friday => out.count(4),
        crate::Weekday::Saturday => out.count(5),
        crate::Weekday::Sunday => out.count(6),
    }
}

pub fn take_weekday(from: &mut In) -> crate::Weekday {
    match from.count() {
        0 => crate::Weekday::Monday,
        1 => crate::Weekday::Tuesday,
        2 => crate::Weekday::Wednesday,
        3 => crate::Weekday::Thursday,
        4 => crate::Weekday::Friday,
        5 => crate::Weekday::Saturday,
        _ => crate::Weekday::Sunday,
    }
}

pub fn put_json(out: &mut Out, it: &crate::Json) {
    match it {
        crate::Json::Null => out.count(0),
        crate::Json::Flag { on } => {
            out.count(1);
            lidra::put_bool(out, on);
        }
        crate::Json::Number { value } => {
            out.count(2);
            lidra::put_text(out, value);
        }
        crate::Json::Words { text } => {
            out.count(3);
            lidra::put_text(out, text);
        }
        crate::Json::Items { items } => {
            out.count(4);
            lidra::put_list(out, items, put_json);
        }
        crate::Json::Fields { fields } => {
            out.count(5);
            lidra::put_map(out, fields, lidra::put_text, put_json);
        }
    }
}

pub fn take_json(from: &mut In) -> crate::Json {
    match from.count() {
        0 => crate::Json::Null,
        1 => crate::Json::Flag { on: lidra::take_bool(from) },
        2 => crate::Json::Number { value: lidra::take_text(from) },
        3 => crate::Json::Words { text: lidra::take_text(from) },
        4 => crate::Json::Items { items: lidra::take_list(from, take_json) },
        _ => crate::Json::Fields { fields: lidra::take_map(from, lidra::take_text, take_json) },
    }
}

pub fn put_sample(out: &mut Out, it: &crate::Sample) {
    lidra::put_bool(out, &it.yes);
    lidra::put_i64(out, &it.whole);
    lidra::put_i32(out, &it.small);
    lidra::put_u8(out, &it.byte);
    lidra::put_u64(out, &it.large);
    lidra::put_f64(out, &it.near);
    lidra::put_f32(out, &it.single);
    lidra::put_text(out, &it.exact);
    lidra::put_text(out, &it.words);
    lidra::put_bytes(out, &it.raw);
    put_email(out, &it.email);
    put_color(out, &it.color);
    put_shape(out, &it.shape);
    lidra::put_option(out, it.span.as_ref(), put_span);
    lidra::put_list(out, &it.names, lidra::put_text);
    lidra::put_map(out, &it.ages, lidra::put_text, lidra::put_i64);
    lidra::put_list(out, &it.colors, put_color);
    lidra::put_text(out, &it.day);
    lidra::put_text(out, &it.at);
    lidra::put_text(out, &it.noon);
    lidra::put_text(out, &it.long);
    put_weekday(out, &it.weekday);
    put_json(out, &it.data);
}

pub fn take_sample(from: &mut In) -> crate::Sample {
    crate::Sample { yes: lidra::take_bool(from), whole: lidra::take_i64(from), small: lidra::take_i32(from), byte: lidra::take_u8(from), large: lidra::take_u64(from), near: lidra::take_f64(from), single: lidra::take_f32(from), exact: lidra::take_text(from), words: lidra::take_text(from), raw: lidra::take_bytes(from), email: take_email(from), color: take_color(from), shape: take_shape(from), span: lidra::take_option(from, take_span), names: lidra::take_list(from, lidra::take_text), ages: lidra::take_map(from, lidra::take_text, lidra::take_i64), colors: lidra::take_list(from, take_color), day: lidra::take_text(from), at: lidra::take_text(from), noon: lidra::take_text(from), long: lidra::take_text(from), weekday: take_weekday(from), data: take_json(from) }
}

pub fn put_too_far(out: &mut Out, it: &crate::TooFar) {
    let _ = (&out, it);
    put_point(out, &it.point);
    lidra::put_f64(out, &it.by);
}

pub fn take_too_far(from: &mut In) -> crate::TooFar {
    crate::TooFar::with(lidra::take_text(from), crate::TooFar::new(take_point(from), lidra::take_f64(from)))
}

pub fn put_email_has_at(out: &mut Out, it: &crate::EmailHasAt) {
    let _ = (&out, it);
}

pub fn take_email_has_at(from: &mut In) -> crate::EmailHasAt {
    crate::EmailHasAt::with(lidra::take_text(from), crate::EmailHasAt::new())
}

pub fn put_span_in_order(out: &mut Out, it: &crate::SpanInOrder) {
    let _ = (&out, it);
}

pub fn take_span_in_order(from: &mut In) -> crate::SpanInOrder {
    crate::SpanInOrder::with(lidra::take_text(from), crate::SpanInOrder::new())
}
