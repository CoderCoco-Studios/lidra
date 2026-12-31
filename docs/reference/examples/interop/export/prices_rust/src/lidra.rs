//! What stands between Rust's values and the bytes that a Lidra library works with.

// The design is in docs/intent/called/called-design.md of Lidra.
#![allow(dead_code)]

use std::any::Any;
use std::os::raw::{c_int, c_void};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::ptr::null_mut;

/// A value as the library reads it.
#[derive(Default)]
pub struct Out(Vec<u8>);

/// A value as the library gives it.
pub struct In {
    bytes: Vec<u8>,
    at: usize,
}

impl Out {
    pub fn flag(&mut self, it: bool) {
        self.0.push(u8::from(it));
    }

    pub fn count(&mut self, it: usize) {
        let it = u32::try_from(it).expect("the library takes no more than 4,294,967,295 of a kind");
        self.0.extend(it.to_le_bytes());
    }

    pub fn bytes(self) -> Vec<u8> {
        self.0
    }

    pub fn raw(&mut self, it: &[u8]) {
        self.count(it.len());
        self.0.extend(it);
    }
}

impl In {
    fn part<const N: usize>(&mut self) -> [u8; N] {
        self.at += N;
        self.bytes[self.at - N..self.at].try_into().unwrap()
    }

    pub fn flag(&mut self) -> bool {
        self.part::<1>() == [1]
    }

    pub fn count(&mut self) -> usize {
        u32::from_le_bytes(self.part()) as usize
    }

    pub fn raw(&mut self) -> Vec<u8> {
        let size = self.count();
        self.at += size;
        self.bytes[self.at - size..self.at].to_vec()
    }
}

// ---- Kinds of values ----

macro_rules! numbers {
    ($($of:ty, $wide:ty, $put:ident, $take:ident;)*) => {$(
        pub fn $put(out: &mut Out, it: &$of) {
            out.0.extend((*it as $wide).to_le_bytes());
        }

        pub fn $take(from: &mut In) -> $of {
            <$wide>::from_le_bytes(from.part()) as $of
        }
    )*};
}

numbers! {
    i8, i64, put_i8, take_i8;
    i16, i64, put_i16, take_i16;
    i32, i64, put_i32, take_i32;
    i64, i64, put_i64, take_i64;
    u8, u64, put_u8, take_u8;
    u16, u64, put_u16, take_u16;
    u32, u64, put_u32, take_u32;
    u64, u64, put_u64, take_u64;
    f32, f64, put_f32, take_f32;
    f64, f64, put_f64, take_f64;
}

pub fn put_bool(out: &mut Out, it: &bool) {
    out.flag(*it);
}

pub fn take_bool(from: &mut In) -> bool {
    from.flag()
}

pub fn put_text<T: AsRef<str> + ?Sized>(out: &mut Out, it: &T) {
    out.raw(it.as_ref().as_bytes());
}

pub fn take_text(from: &mut In) -> String {
    String::from_utf8(from.raw()).expect("the library gives whole text")
}

pub fn put_bytes<T: AsRef<[u8]> + ?Sized>(out: &mut Out, it: &T) {
    out.raw(it.as_ref());
}

pub fn take_bytes(from: &mut In) -> Vec<u8> {
    from.raw()
}

pub fn put_option<T: ?Sized>(out: &mut Out, it: Option<&T>, put: impl Fn(&mut Out, &T)) {
    out.flag(it.is_some());
    if let Some(it) = it {
        put(out, it);
    }
}

pub fn take_option<T>(from: &mut In, take: impl Fn(&mut In) -> T) -> Option<T> {
    if from.flag() { Some(take(from)) } else { None }
}

pub fn put_list<T>(out: &mut Out, it: &[T], put: impl Fn(&mut Out, &T)) {
    out.count(it.len());
    it.iter().for_each(|one| put(out, one));
}

pub fn take_list<T>(from: &mut In, take: impl Fn(&mut In) -> T) -> Vec<T> {
    (0..from.count()).map(|_| take(from)).collect()
}

pub fn put_map<K, V>(out: &mut Out, it: &[(K, V)], key: impl Fn(&mut Out, &K), value: impl Fn(&mut Out, &V)) {
    out.count(it.len());
    for (one, other) in it {
        key(out, one);
        value(out, other);
    }
}

pub fn take_map<K, V>(from: &mut In, key: impl Fn(&mut In) -> K, value: impl Fn(&mut In) -> V) -> Vec<(K, V)> {
    (0..from.count()).map(|_| (key(from), value(from))).collect()
}

// ---- Access ----

/// What narrowed a kind of access, step by step. Without any it is all of it.
// @spec CALLED-050
pub type Steps = Vec<(u8, String)>;

pub fn and(steps: &Steps, how: u8, what: &str) -> Steps {
    steps.iter().cloned().chain([(how, what.to_string())]).collect()
}

pub fn put_steps(out: &mut Out, steps: &Steps) {
    out.count(steps.len());
    for (how, what) in steps {
        out.0.push(*how);
        put_text(out, what);
    }
}

// ---- Calls ----

/// How a function of the caller's ended, and what it gave.
pub type Reply = (c_int, Out);

pub fn gives(put: impl FnOnce(&mut Out)) -> Reply {
    let mut out = Out::default();
    put(&mut out);
    (0, out)
}

/// What a function of the caller's failed with, by the place of the error among the library's.
pub fn fails(at: usize, put: impl FnOnce(&mut Out)) -> Reply {
    let mut out = Out::default();
    out.count(at);
    put(&mut out);
    (1, out)
}

pub type Ask<'a> = &'a mut dyn FnMut(&mut In) -> Reply;

struct Asked<'a, 'b> {
    asks: &'a mut [Ask<'b>],
    panicked: Option<Box<dyn Any + Send>>,
}

extern "C" {
    #[link_name = "lidra_94537aef74c13a9a290074dd_call"]
    fn call(what: c_int, given: *const u8, size: i64, out: *mut *mut u8, out_size: *mut i64, ask: extern "C" fn(*mut c_void, c_int, *const u8, i64, *mut *mut u8, *mut i64) -> c_int, with: *mut c_void) -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    fn free(it: *mut c_void);
}

/// The bytes at a place that the library names, which may be none.
unsafe fn bytes(at: *const u8, size: i64) -> Vec<u8> {
    if at.is_null() || size <= 0 { Vec::new() } else { std::slice::from_raw_parts(at, size as usize).to_vec() }
}

/// Runs a function of the caller's, on the thread that made the call.
// @spec CALLED-060, CALLED-061
extern "C" fn ask(with: *mut c_void, which: c_int, given: *const u8, size: i64, out: *mut *mut u8, out_size: *mut i64) -> c_int {
    // The library hands back what `run` gave it, while that call lasts.
    let asked = unsafe { &mut *with.cast::<Asked>() };
    let reply = catch_unwind(AssertUnwindSafe(|| {
        let mut from = In { bytes: unsafe { bytes(given, size) }, at: 0 };
        (asked.asks[which as usize])(&mut from)
    }));
    match reply {
        Ok((how, Out(made))) => unsafe {
            let room = malloc(made.len() + 1).cast::<u8>();
            if room.is_null() {
                std::process::abort();
            }
            room.copy_from_nonoverlapping(made.as_ptr(), made.len());
            *out = room;
            *out_size = made.len() as i64;
            how
        },
        Err(why) => {
            asked.panicked = Some(why);
            3
        }
    }
}

/// Calls the library. Gives its result, or the listed error that it fails with.
// @spec CALLED-040, CALLED-042
#[track_caller]
pub fn run(what: c_int, given: Out, asks: &mut [Ask]) -> Result<In, In> {
    let mut asked = Asked { asks, panicked: None };
    let (mut out, mut size) = (null_mut(), 0);
    let (how, made) = unsafe {
        let how = call(what, given.0.as_ptr(), given.0.len() as i64, &mut out, &mut size, ask, (&mut asked as *mut Asked).cast());
        let made = bytes(out, size);
        free(out.cast());
        (how, made)
    };
    if how != 0 {
        if let Some(why) = asked.panicked {
            resume_unwind(why);
        }
    }
    match how {
        0 => Ok(In { bytes: made, at: 0 }),
        1 => Err(In { bytes: made, at: 0 }),
        4 => panic!("what it was given is not {}", String::from_utf8_lossy(&made)),
        _ => panic!("{}", String::from_utf8_lossy(&made)),
    }
}

/// Calls a function that lists no errors.
#[track_caller]
pub fn sure(what: c_int, given: Out, asks: &mut [Ask]) -> In {
    match run(what, given, asks) {
        Ok(made) | Err(made) => made,
    }
}

/// A value from its bytes, for what the library holds from the start.
pub fn held<T>(bytes: &[u8], take: impl Fn(&mut In) -> T) -> T {
    take(&mut In { bytes: bytes.to_vec(), at: 0 })
}
