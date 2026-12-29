// Calls a Rust library for a Lidra program. A message is a row of 8 bytes at a time:
// which function, and what it is given. The answer is a 0 and the result, or a 1 and
// what went wrong.
#![allow(warnings)]
use std::any::Any;
use std::borrow::{Borrow, Cow};
use std::cell::{Cell, RefCell, UnsafeCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::ffi::{OsStr, OsString};
use std::hash::{BuildHasher, Hash};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once, Weak};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct Fault {
    name: String,
    code: String,
    said: String,
    /// The program's number for its own error, if this is one.
    number: i64,
}
pub type Got<T> = Result<T, Fault>;

pub fn fault(name: impl Into<String>, said: impl Into<String>) -> Fault {
    Fault { name: name.into(), code: String::new(), said: said.into(), number: 0 }
}

/// A system error goes by its kind.
pub fn io_fault(e: &std::io::Error) -> Fault {
    Fault { name: format!("{:?}", e.kind()), code: e.raw_os_error().map_or(String::new(), |code| code.to_string()), said: e.to_string(), number: 0 }
}

// ---- What stays here ----

/// A value that stays here for the program, and what it points into. The value goes first.
pub struct Held {
    it: UnsafeCell<Option<Box<dyn Any>>>,
    name: &'static str,
    keeps: Mutex<Vec<Arc<dyn Any>>>,
    /// Whether a call that runs now may change it.
    changing: AtomicBool,
    /// Whether any thread may use it, and if not, how many calls do and on which.
    shared: bool,
    users: Mutex<(usize, Option<std::thread::ThreadId>)>,
    /// The runs of a function of the program that it, or what it points into, was lent for.
    lent: Mutex<Vec<u64>>,
    ended: AtomicBool,
}

#[derive(Default)]
pub struct Store {
    all: Vec<Option<Arc<Held>>>,
    free: Vec<usize>,
    /// What each run of a function of the program was lent.
    lent: BTreeMap<u64, Vec<Weak<Held>>>,
}
unsafe impl Send for Store {}
static STORE: Mutex<Store> = Mutex::new(Store { all: Vec::new(), free: Vec::new(), lent: BTreeMap::new() });

fn open<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Who may touch what is held: one thread at a time, as often as it likes.
static TURNS: Mutex<(Option<std::thread::ThreadId>, usize)> = Mutex::new((None, 0));
static NEXT: Condvar = Condvar::new();
thread_local! {
    /// How many calls run on this thread, and how many functions of the program for a
    /// thread that the library started, whose own call has the turn already.
    static INSIDE: Cell<usize> = const { Cell::new(0) };
    static GUEST: Cell<usize> = const { Cell::new(0) };
}
pub struct Turn;
impl Turn {
    fn take() -> Option<Turn> {
        if GUEST.get() > 0 {
            return None;
        }
        let me = std::thread::current().id();
        let mut turns = open(&TURNS);
        while turns.0.is_some_and(|has| has != me) {
            turns = NEXT.wait(turns).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        *turns = (Some(me), turns.1 + 1);
        Some(Turn)
    }

    /// Does something for which other threads may have the turn.
    fn lends<T>(it: impl FnOnce() -> T) -> T {
        let me = Some(std::thread::current().id());
        let mut turns = open(&TURNS);
        let count = if turns.0 == me { turns.1 } else { 0 };
        if count > 0 {
            *turns = (None, 0);
            NEXT.notify_one();
        }
        drop(turns);
        let made = it();
        for _ in 0..count {
            std::mem::forget(Turn::take());
        }
        made
    }
}
impl Drop for Turn {
    fn drop(&mut self) {
        let mut turns = open(&TURNS);
        turns.1 -= 1;
        if turns.1 == 0 {
            turns.0 = None;
            NEXT.notify_one();
        }
    }
}

impl Store {
    fn put(&mut self, held: Arc<Held>) -> usize {
        match self.free.pop() {
            Some(at) => {
                self.all[at] = Some(held);
                at + 1
            }
            None => {
                self.all.push(Some(held));
                self.all.len()
            }
        }
    }

    fn end(&mut self, place: usize) -> Option<Arc<Held>> {
        let gone = self.all.get_mut(place.wrapping_sub(1))?.take();
        self.free.push(place - 1);
        gone
    }

    fn lends(&mut self, held: &Arc<Held>, runs: &[u64]) {
        for run in runs {
            open(&held.lent).push(*run);
            if let Some(all) = self.lent.get_mut(run) {
                all.push(Arc::downgrade(held));
            }
        }
    }
}

// ---- One call ----

pub struct Call {
    at: *const u8,
    out: Vec<u8>,
    turn: Option<Turn>,
    /// Whether the result may point into what the call was given.
    borrows: bool,
    keeps: Vec<Arc<dyn Any>>,
    given: Vec<Arc<Held>>,
    changing: Vec<Arc<Held>>,
    made: Vec<usize>,
    /// The run of a function that all it gives is lent for.
    lends: Option<u64>,
}

impl Drop for Call {
    fn drop(&mut self) {
        self.changing.iter().for_each(|held| held.changing.store(false, Ordering::Release));
        self.given.iter().filter(|held| !held.shared).for_each(|held| open(&held.users).0 -= 1);
    }
}

/// The runs that something kept was lent for.
fn lent_for(keeps: &[Arc<dyn Any>]) -> Vec<u64> {
    let mut runs: Vec<u64> = keeps.iter().filter_map(|it| it.downcast_ref::<Held>()).flat_map(|held| open(&held.lent).clone()).collect();
    runs.sort();
    runs.dedup();
    runs
}

impl Call {
    fn of(at: *const u8, out: Vec<u8>) -> Call {
        Call { at, out, turn: None, borrows: false, keeps: vec![], given: vec![], changing: vec![], made: vec![], lends: None }
    }

    fn number(&mut self) -> i64 {
        let mut bytes = [0; 8];
        unsafe {
            std::ptr::copy_nonoverlapping(self.at, bytes.as_mut_ptr(), 8);
            self.at = self.at.add(8);
        }
        i64::from_le_bytes(bytes)
    }

    fn bytes(&mut self) -> &'static [u8] {
        let size = self.number() as usize;
        let from = self.at;
        unsafe {
            self.at = self.at.add(((size + 7) & !7) + 8);
            std::slice::from_raw_parts(from, size)
        }
    }

    pub fn starts(&mut self, holds: bool, borrows: bool) {
        self.borrows = borrows;
        if holds {
            self.turn = Turn::take();
        }
    }

    fn put(&mut self, number: i64) {
        self.out.extend(number.to_le_bytes());
    }

    fn put_bytes(&mut self, bytes: &[u8]) {
        self.put(bytes.len() as i64);
        self.out.extend(bytes);
        self.out.resize((self.out.len() + 7) & !7, 0);
    }

    /// Has a value live as long as anything that points into it.
    pub fn keep<T: 'static>(&mut self, it: T) -> &'static T {
        let kept = Arc::new(it);
        let at = Arc::as_ptr(&kept);
        self.keeps.push(kept);
        unsafe { &*at }
    }

    fn held(&mut self) -> Got<Arc<Held>> {
        let place = self.number() as usize;
        let known = open(&STORE).all.get(place.wrapping_sub(1)).and_then(|it| it.clone());
        let held = known.ok_or_else(|| fault("Gone", "this is no longer there"))?;
        if held.ended.load(Ordering::Acquire) {
            return Err(fault("Ended", format!("this {} was only lent to a function, which is over", held.name)));
        }
        if held.changing.load(Ordering::Acquire) {
            return Err(match self.changing.iter().any(|own| Arc::ptr_eq(own, &held)) {
                true => in_use(held.name),
                false => fault("InUse", format!("this {} is being changed by the call that runs this function", held.name)),
            });
        }
        if !held.shared {
            let me = Some(std::thread::current().id());
            let users = open(&held.users);
            if users.0 > 0 && users.1 != me {
                return Err(fault("InUse", format!("this {} stays on one thread, and another uses it", held.name)));
            }
        }
        Ok(held)
    }

    fn uses(&mut self, held: Arc<Held>) {
        if !held.shared {
            let mut users = open(&held.users);
            *users = (users.0 + 1, Some(std::thread::current().id()));
        }
        self.given.push(held);
    }

    pub fn lend<T: 'static>(&mut self) -> Got<&'static T> {
        let held = self.held()?;
        let own = unsafe { &*held.it.get() }.as_ref().ok_or_else(|| used_up(held.name))?;
        let it = own.downcast_ref::<T>().or_else(|| own.downcast_ref::<&'static T>().map(|it| *it)).or_else(|| own.downcast_ref::<&'static mut T>().map(|it| &**it)).ok_or_else(|| fault("Other", format!("this {} is of another kind", held.name)))?;
        let it = it as *const T;
        self.keeps.push(held.clone());
        self.uses(held);
        Ok(unsafe { &*it })
    }

    pub fn lend_to_change<T: 'static>(&mut self) -> Got<&'static mut T> {
        let held = self.held()?;
        // One is the store's and one is this call's.
        if Arc::strong_count(&held) > 2 {
            return Err(in_use(held.name));
        }
        let own = unsafe { &mut *held.it.get() }.as_mut().ok_or_else(|| used_up(held.name))?;
        let it = match own.is::<T>() {
            true => own.downcast_mut::<T>(),
            false => own.downcast_mut::<&'static mut T>().map(|it| &mut **it),
        };
        let it = it.ok_or_else(|| in_use(held.name))? as *mut T;
        held.changing.store(true, Ordering::Release);
        self.changing.push(held.clone());
        self.keeps.push(held.clone());
        self.uses(held);
        Ok(unsafe { &mut *it })
    }

    pub fn use_up<T: 'static>(&mut self) -> Got<T> {
        let held = self.held()?;
        let own = unsafe { &mut *held.it.get() };
        match own {
            None => return Err(used_up(held.name)),
            Some(it) if Arc::strong_count(&held) > 2 || !it.is::<T>() => return Err(in_use(held.name)),
            _ => {}
        }
        let it = own.take().and_then(|it| it.downcast::<T>().ok()).ok_or_else(|| used_up(held.name))?;
        // What it pointed into goes along.
        self.keeps.extend(std::mem::take(&mut *open(&held.keeps)));
        Ok(*it)
    }

    pub fn hold(&mut self, it: Box<dyn Any>, name: &'static str, shared: bool) -> Got<()> {
        let keeps = if self.borrows { self.keeps.clone() } else { Vec::new() };
        let runs = self.lends.map_or_else(|| lent_for(&keeps), |run| vec![run]);
        let held = Arc::new(Held { it: UnsafeCell::new(Some(it)), name, keeps: Mutex::new(keeps), changing: AtomicBool::new(false), shared, users: Mutex::new((0, None)), lent: Mutex::new(Vec::new()), ended: AtomicBool::new(false) });
        if self.turn.is_none() {
            self.turn = Turn::take();
        }
        let mut store = open(&STORE);
        store.lends(&held, &runs);
        let place = store.put(held);
        self.made.push(place);
        self.put(place as i64);
        Ok(())
    }

    /// Has the first held value that the call was given keep the others.
    pub fn attach(&mut self) {
        if let Some(first) = self.given.first() {
            let own = Arc::as_ptr(first) as *const u8;
            let more: Vec<Arc<dyn Any>> = self.keeps.iter().filter(|it| Arc::as_ptr(it) as *const u8 != own).cloned().collect();
            // What was lent to a function takes along whatever points into it.
            open(&STORE).lends(first, &lent_for(&more));
            open(&first.keeps).extend(more);
        }
    }

    /// Has what the library may keep for good stay for good.
    pub fn leak(&mut self) -> Got<()> {
        if let Some(held) = self.given.iter().find(|held| !open(&held.lent).is_empty()) {
            return Err(fault("Ended", format!("this {} is only lent to a function, and the crate may keep it for good", held.name)));
        }
        std::mem::forget(self.keeps.clone());
        Ok(())
    }
}

/// Whether any thread may use a type.
pub struct Threads<T>(pub std::marker::PhantomData<T>);
impl<T: Send + Sync> Threads<T> {
    pub const FREE: bool = true;
}
pub trait OneThread {
    const FREE: bool = false;
}
impl<T> OneThread for Threads<T> {}

fn used_up(name: &str) -> Fault {
    fault("UsedUp", format!("this {name} was used up by an earlier call"))
}

fn in_use(name: &str) -> Fault {
    fault("InUse", format!("this {name} cannot change while something that came from it is still there"))
}

// ---- What crosses ----

pub trait Take: Sized + 'static {
    fn take(c: &mut Call) -> Got<Self>;
    fn lend(c: &mut Call) -> Got<&'static Self> {
        let it = Self::take(c)?;
        Ok(c.keep(it))
    }
    fn take_all(c: &mut Call) -> Got<Vec<Self>> {
        let count = c.number();
        (0..count).map(|_| Self::take(c)).collect()
    }
}

pub trait Give {
    /// What has no size of its own is only ever given by reference.
    fn give(self, _: &mut Call) -> Got<()>
    where
        Self: Sized,
    {
        unreachable!()
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()>;
    fn give_all(all: Vec<Self>, c: &mut Call) -> Got<()>
    where
        Self: Sized,
    {
        c.put(all.len() as i64);
        all.into_iter().try_for_each(|it| it.give(c))
    }
    fn give_refs(all: &'static [Self], c: &mut Call) -> Got<()>
    where
        Self: Sized,
    {
        c.put(all.len() as i64);
        all.iter().try_for_each(|it| Self::give_ref(it, c))
    }
}

impl<T: Take> Take for &'static T {
    fn take(c: &mut Call) -> Got<Self> {
        T::lend(c)
    }
}
impl<T: Give + ?Sized> Give for &'static T {
    fn give(self, c: &mut Call) -> Got<()> {
        T::give_ref(self, c)
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        T::give_ref(*it, c)
    }
}

macro_rules! numbers {
    ($($of:ty)*) => {$(
        impl Take for $of {
            fn take(c: &mut Call) -> Got<Self> {
                Ok(c.number() as $of)
            }
        }
        impl Give for $of {
            fn give(self, c: &mut Call) -> Got<()> {
                Ok(c.put(self as i64))
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                (*it).give(c)
            }
        }
    )*};
}
impl Take for std::cmp::Ordering {
    fn take(c: &mut Call) -> Got<Self> {
        Ok(c.number().cmp(&0))
    }
}
impl Give for std::cmp::Ordering {
    fn give(self, c: &mut Call) -> Got<()> {
        Ok(c.put(self as i64))
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        (*it).give(c)
    }
}
numbers!(i8 i16 i32 i64 u16 u32 u64);

impl Take for u8 {
    fn take(c: &mut Call) -> Got<Self> {
        Ok(c.number() as u8)
    }
    fn take_all(c: &mut Call) -> Got<Vec<Self>> {
        Ok(c.bytes().to_vec())
    }
}
impl Give for u8 {
    fn give(self, c: &mut Call) -> Got<()> {
        Ok(c.put(self as i64))
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        (*it).give(c)
    }
    fn give_all(all: Vec<Self>, c: &mut Call) -> Got<()> {
        Ok(c.put_bytes(&all))
    }
    fn give_refs(all: &'static [Self], c: &mut Call) -> Got<()> {
        Ok(c.put_bytes(all))
    }
}

macro_rules! sizes {
    ($($of:ty)*) => {$(
        impl Take for $of {
            fn take(c: &mut Call) -> Got<Self> {
                let number = c.number();
                number.try_into().map_err(|_| fault("OutOfRange", format!("it takes no number like {number}")))
            }
        }
        impl Give for $of {
            fn give(self, c: &mut Call) -> Got<()> {
                let number = i64::try_from(self).map_err(|_| fault("OutOfRange", format!("it gave {self}, more than an Int holds")))?;
                Ok(c.put(number))
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                (*it).give(c)
            }
        }
    )*};
}
sizes!(usize isize);

macro_rules! plain {
    ($($of:ty, $from:expr, $to:expr;)*) => {$(
        impl Take for $of {
            fn take(c: &mut Call) -> Got<Self> {
                let number = c.number();
                $from(number)
            }
        }
        impl Give for $of {
            fn give(self, c: &mut Call) -> Got<()> {
                let number = $to(self)?;
                Ok(c.put(number))
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                it.clone().give(c)
            }
        }
    )*};
}
fn too_long<E>(_: E) -> Fault {
    fault("OutOfRange", "it gave a time that is too long")
}
plain! {
    f64, |bits| Ok(f64::from_bits(bits as u64)), |it: f64| Ok(it.to_bits() as i64);
    f32, |bits| Ok(f64::from_bits(bits as u64) as f32), |it: f32| Ok((it as f64).to_bits() as i64);
    bool, |it| Ok(it != 0), |it| Ok(it as i64);
    Duration, |n: i64| u64::try_from(n).map(Duration::from_nanos).map_err(|_| fault("OutOfRange", "it takes no time below 0")), |it: Duration| i64::try_from(it.as_nanos()).map_err(too_long);
    SystemTime, |n: i64| Ok(if n < 0 { UNIX_EPOCH - Duration::from_nanos(n.unsigned_abs()) } else { UNIX_EPOCH + Duration::from_nanos(n as u64) }), |it: SystemTime| match it.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_nanos()).map_err(too_long),
        Err(before) => i64::try_from(before.duration().as_nanos()).map(|n| -n).map_err(too_long),
    };
}

fn text(c: &mut Call) -> Got<&'static str> {
    std::str::from_utf8(c.bytes()).map_err(|_| fault("NotText", "it was given a text with broken letters"))
}

impl Take for char {
    fn take(c: &mut Call) -> Got<Self> {
        let said = text(c)?;
        let mut letters = said.chars();
        match (letters.next(), letters.next()) {
            (Some(letter), None) => Ok(letter),
            _ => Err(fault("OneLetter", format!("it takes one letter, and was given {said:?}"))),
        }
    }
}
impl Give for char {
    fn give(self, c: &mut Call) -> Got<()> {
        Ok(c.put_bytes(self.encode_utf8(&mut [0; 4]).as_bytes()))
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        (*it).give(c)
    }
}

impl Take for &'static str {
    fn take(c: &mut Call) -> Got<Self> {
        let said = text(c)?;
        Ok(if c.borrows { c.keep(said.to_string()) } else { said })
    }
}
impl Give for str {
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        Ok(c.put_bytes(it.as_bytes()))
    }
}
macro_rules! texts {
    ($($of:ty)*) => {$(
        impl Take for $of {
            fn take(c: &mut Call) -> Got<Self> {
                Ok(<$of>::from(text(c)?.to_string()))
            }
        }
    )*};
}
texts!(String PathBuf OsString Box<str> Rc<str> Arc<str> Cow<'static, str>);
impl Give for String {
    fn give(self, c: &mut Call) -> Got<()> {
        Ok(c.put_bytes(self.as_bytes()))
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        Ok(c.put_bytes(it.as_bytes()))
    }
}
macro_rules! system_texts {
    ($($own:ty, $lent:ty;)*) => {$(
        impl Take for &'static $lent {
            fn take(c: &mut Call) -> Got<Self> {
                Ok(<$lent>::new(<&'static str>::take(c)?))
            }
        }
        impl Give for $lent {
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                let it: &OsStr = it.as_ref();
                it.to_str().ok_or_else(|| fault("NotText", "it gave a name that is no text")).map(|it| c.put_bytes(it.as_bytes()))
            }
        }
        impl Give for $own {
            fn give(self, c: &mut Call) -> Got<()> {
                let it: &OsStr = self.as_ref();
                it.to_str().ok_or_else(|| fault("NotText", "it gave a name that is no text")).map(|it| c.put_bytes(it.as_bytes()))
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                it.clone().give(c)
            }
        }
    )*};
}
system_texts! { PathBuf, Path; OsString, OsStr; }

impl<T: Take> Take for Vec<T> {
    fn take(c: &mut Call) -> Got<Self> {
        T::take_all(c)
    }
}
impl<T: Give> Give for Vec<T> {
    fn give(self, c: &mut Call) -> Got<()> {
        T::give_all(self, c)
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        T::give_refs(it, c)
    }
}
impl<T: Take> Take for &'static [T] {
    fn take(c: &mut Call) -> Got<Self> {
        let all = T::take_all(c)?;
        Ok(c.keep(all))
    }
}
impl<T: Give> Give for [T] {
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        T::give_refs(it, c)
    }
}
impl<T: Take, const N: usize> Take for [T; N] {
    fn take(c: &mut Call) -> Got<Self> {
        T::take_all(c)?.try_into().map_err(|all: Vec<T>| fault("OutOfRange", format!("it takes {N} of them, and was given {}", all.len())))
    }
}
impl<T: Give, const N: usize> Give for [T; N] {
    fn give(self, c: &mut Call) -> Got<()> {
        T::give_all(self.into(), c)
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        T::give_refs(it, c)
    }
}
impl<T: Take> Take for VecDeque<T> {
    fn take(c: &mut Call) -> Got<Self> {
        T::take_all(c).map(Into::into)
    }
}
impl<T: Give> Give for VecDeque<T> {
    fn give(self, c: &mut Call) -> Got<()> {
        T::give_all(self.into(), c)
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        c.put(it.len() as i64);
        it.iter().try_for_each(|it| T::give_ref(it, c))
    }
}

impl<T: Take> Take for Option<T> {
    fn take(c: &mut Call) -> Got<Self> {
        Ok(if c.number() == 0 { None } else { Some(T::take(c)?) })
    }
}
impl<T: Give> Give for Option<T> {
    fn give(self, c: &mut Call) -> Got<()> {
        c.put(self.is_some() as i64);
        self.map_or(Ok(()), |it| it.give(c))
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        c.put(it.is_some() as i64);
        it.as_ref().map_or(Ok(()), |it| T::give_ref(it, c))
    }
}

impl<T: Take> Take for Box<T> {
    fn take(c: &mut Call) -> Got<Self> {
        T::take(c).map(Box::new)
    }
}
impl<T: Take> Take for Box<[T]> {
    fn take(c: &mut Call) -> Got<Self> {
        T::take_all(c).map(Into::into)
    }
}
impl<T: Give> Give for Box<T> {
    fn give(self, c: &mut Call) -> Got<()> {
        (*self).give(c)
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        T::give_ref(it, c)
    }
}
macro_rules! unsized_boxes {
    ($($of:ty),*) => {$(
        impl Give for Box<$of> {
            fn give(self, c: &mut Call) -> Got<()> {
                let it = c.keep(self);
                <$of>::give_ref(&**it, c)
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                <$of>::give_ref(&**it, c)
            }
        }
    )*};
}
unsized_boxes!(str, [u8]);
macro_rules! counted {
    ($($of:ident)*) => {$(
        impl<T: Take> Take for $of<T> {
            fn take(c: &mut Call) -> Got<Self> {
                T::take(c).map($of::new)
            }
        }
        impl<T: Give + ?Sized + 'static> Give for $of<T> {
            fn give(self, c: &mut Call) -> Got<()> {
                let it = c.keep(self);
                T::give_ref(&**it, c)
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                T::give_ref(&**it, c)
            }
        }
    )*};
}
counted!(Rc Arc);
impl<T: Take + Clone> Take for Cow<'static, [T]> {
    fn take(c: &mut Call) -> Got<Self> {
        T::take_all(c).map(Cow::Owned)
    }
}
impl<T: Give + ToOwned + ?Sized + 'static> Give for Cow<'static, T>
where
    T::Owned: Give,
{
    fn give(self, c: &mut Call) -> Got<()> {
        match self {
            Cow::Borrowed(it) => T::give_ref(it, c),
            Cow::Owned(it) => it.give(c),
        }
    }
    fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
        T::give_ref(&**it, c)
    }
}

/// Puts entries in an order that is the same each time, since these have none.
fn in_order(c: &mut Call, count: usize, entries: impl Iterator<Item = Box<dyn FnOnce(&mut Call) -> Got<()>>>) -> Got<()> {
    c.put(count as i64);
    let start = c.out.len();
    let mut parts = Vec::new();
    for entry in entries {
        let from = c.out.len();
        entry(c)?;
        parts.push(c.out[from..].to_vec());
    }
    parts.sort();
    c.out.truncate(start);
    c.out.extend(parts.concat());
    Ok(())
}

macro_rules! maps {
    ($($of:ident [$($more:tt)*] $sorted:expr;)*) => {$(
        impl<K: Take + $($more)*, V: Take> Take for $of<K, V> {
            fn take(c: &mut Call) -> Got<Self> {
                let count = c.number();
                (0..count).map(|_| Ok((K::take(c)?, V::take(c)?))).collect()
            }
        }
        impl<K: Give + 'static, V: Give + 'static> Give for $of<K, V> {
            fn give(self, c: &mut Call) -> Got<()> {
                if $sorted {
                    c.put(self.len() as i64);
                    return self.into_iter().try_for_each(|(k, v)| k.give(c).and_then(|()| v.give(c)));
                }
                in_order(c, self.len(), self.into_iter().map(|(k, v)| Box::new(move |c: &mut Call| k.give(c).and_then(|()| v.give(c))) as Box<dyn FnOnce(&mut Call) -> Got<()>>))
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                if $sorted {
                    c.put(it.len() as i64);
                    return it.iter().try_for_each(|(k, v)| K::give_ref(k, c).and_then(|()| V::give_ref(v, c)));
                }
                in_order(c, it.len(), it.iter().map(|(k, v)| Box::new(move |c: &mut Call| K::give_ref(k, c).and_then(|()| V::give_ref(v, c))) as Box<dyn FnOnce(&mut Call) -> Got<()>>))
            }
        }
    )*};
}
maps! { HashMap [Eq + Hash] false; BTreeMap [Ord] true; }
macro_rules! sets {
    ($($of:ident [$($more:tt)*] $sorted:expr;)*) => {$(
        impl<T: Take + $($more)*> Take for $of<T> {
            fn take(c: &mut Call) -> Got<Self> {
                let count = c.number();
                (0..count).map(|_| T::take(c)).collect()
            }
        }
        impl<T: Give + 'static> Give for $of<T> {
            fn give(self, c: &mut Call) -> Got<()> {
                if $sorted {
                    c.put(self.len() as i64);
                    return self.into_iter().try_for_each(|it| it.give(c));
                }
                in_order(c, self.len(), self.into_iter().map(|it| Box::new(move |c: &mut Call| it.give(c)) as Box<dyn FnOnce(&mut Call) -> Got<()>>))
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                if $sorted {
                    c.put(it.len() as i64);
                    return it.iter().try_for_each(|it| T::give_ref(it, c));
                }
                in_order(c, it.len(), it.iter().map(|it| Box::new(move |c: &mut Call| T::give_ref(it, c)) as Box<dyn FnOnce(&mut Call) -> Got<()>>))
            }
        }
    )*};
}
sets! { HashSet [Eq + Hash] false; BTreeSet [Ord] true; }

macro_rules! tuples {
    ($(($($of:ident $at:tt)*))*) => {$(
        impl<$($of: Take),*> Take for ($($of,)*) {
            fn take(c: &mut Call) -> Got<Self> {
                Ok(($($of::take(c)?,)*))
            }
        }
        impl<$($of: Give + 'static),*> Give for ($($of,)*) {
            fn give(self, c: &mut Call) -> Got<()> {
                $(self.$at.give(c)?;)*
                Ok(())
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                $($of::give_ref(&it.$at, c)?;)*
                Ok(())
            }
        }
    )*};
}
tuples! { () (A 0) (A 0 B 1) (A 0 B 1 C 2) (A 0 B 1 C 2 D 3) (A 0 B 1 C 2 D 3 E 4) (A 0 B 1 C 2 D 3 E 4 F 5) }

/// A type that stays here. One that can be copied is copied where the library uses it up.
macro_rules! held {
    ($of:ty, $name:literal, copied) => {
        impl Take for $of {
            fn take(c: &mut Call) -> Got<Self> {
                c.lend::<$of>().map(|it| it.clone())
            }
            fn lend(c: &mut Call) -> Got<&'static Self> {
                c.lend()
            }
        }
        impl Give for $of {
            fn give(self, c: &mut Call) -> Got<()> {
                c.hold(Box::new(self), $name, <Threads<$of>>::FREE)
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                c.hold(Box::new(it.clone()), $name, <Threads<$of>>::FREE)
            }
        }
    };
    ($of:ty, $name:literal, used_up) => {
        impl Take for $of {
            fn take(c: &mut Call) -> Got<Self> {
                c.use_up()
            }
            fn lend(c: &mut Call) -> Got<&'static Self> {
                c.lend()
            }
        }
        impl Give for $of {
            fn give(self, c: &mut Call) -> Got<()> {
                c.hold(Box::new(self), $name, <Threads<$of>>::FREE)
            }
            fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {
                c.hold(Box::new(it), $name, <Threads<$of>>::FREE)
            }
        }
    };
}

// ---- The way in ----

extern "C" {
    fn malloc(size: usize) -> *mut u8;
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "lidra")]
extern "C" {
    fn panicked(said: *const u8, size: usize);
}

thread_local! {
    static SAID: RefCell<String> = const { RefCell::new(String::new()) };
}

fn listen(about: &std::panic::PanicHookInfo) {
    let it = about.payload();
    let said = it.downcast_ref::<&str>().map(|it| it.to_string()).or_else(|| it.downcast_ref::<String>().cloned()).unwrap_or_else(|| "it gave up".into());
    #[cfg(target_arch = "wasm32")]
    unsafe {
        panicked(said.as_ptr(), said.len())
    }
    let _ = SAID.try_with(|to| *to.borrow_mut() = said);
}

/// Works on one message. The answer is the program's to free.
/// # Safety
/// The message is one that Lidra wrote for this bridge.
#[no_mangle]
pub unsafe extern "C" fn lidra_entry(message: *const u8, answer: *mut *mut u8, size: *mut i64) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::panic::set_hook(Box::new(listen)));
    INSIDE.set(INSIDE.get() + 1);
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut call = Call::of(message, vec![0; 8]);
        let which = call.number();
        if which == 0 {
            let place = call.number() as usize;
            call.turn = Turn::take();
            let gone = open(&STORE).end(place);
            drop(gone);
            return std::mem::take(&mut call.out);
        }
        match lidra_call(which, &mut call) {
            Ok(()) => std::mem::take(&mut call.out),
            Err(why) => {
                for place in std::mem::take(&mut call.made) {
                    let gone = open(&STORE).end(place);
                    drop(gone);
                }
                told(why)
            }
        }
    }));
    INSIDE.set(INSIDE.get() - 1);
    let mut made = done.unwrap_or_else(|why| {
        //glue: if let Some(stopped) = why.downcast_ref::<Stopped>() { return told(stopped.fault()) }
        told(fault("Panic", SAID.with(|said| said.take())))
    });
    //glue: with_ended(&mut made);
    let room = malloc(made.len());
    std::ptr::copy_nonoverlapping(made.as_ptr(), room, made.len());
    *answer = room;
    *size = made.len() as i64;
}

fn told(why: Fault) -> Vec<u8> {
    let mut call = Call::of(std::ptr::null(), vec![]);
    call.put(if why.number == 0 { 1 } else { -why.number });
    [why.name, why.code, why.said].iter().for_each(|part| call.put_bytes(part.as_bytes()));
    std::mem::take(&mut call.out)
}
