
// ---- Functions of the program ----

/// What a function of the program failed with, by the program's number for it, or what
/// kept it from running.
#[derive(Debug, Clone)]
pub struct Stopped {
    number: i64,
    name: String,
    said: String,
}
impl std::fmt::Display for Stopped {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        to.write_str(&self.said)
    }
}
impl std::error::Error for Stopped {}
impl From<Stopped> for String {
    fn from(it: Stopped) -> String {
        it.said
    }
}
impl From<Fault> for Stopped {
    fn from(it: Fault) -> Stopped {
        Stopped { number: it.number, name: it.name, said: it.said }
    }
}
impl Stopped {
    fn fault(&self) -> Fault {
        Fault { number: self.number, ..fault(self.name.clone(), self.said.clone()) }
    }

    /// Ends the library's call where nothing in it can say that this went wrong.
    // @spec GLUE-008
    pub fn stop(self) -> ! {
        if cfg!(target_arch = "wasm32") {
            panic!("{}", self.said);
        }
        std::panic::resume_unwind(Box::new(self))
    }
}

/// The last failure that the library was told of.
static LAST: Mutex<Option<Stopped>> = Mutex::new(None);
/// Those that nothing has any more. The next answer tells the program.
static ENDED: Mutex<Vec<i64>> = Mutex::new(Vec::new());

fn with_ended(out: &mut Vec<u8>) {
    let ended = std::mem::take(&mut *open(&ENDED));
    ended.iter().chain([&(ended.len() as i64)]).for_each(|number| out.extend(number.to_le_bytes()));
}

/// Finds a failure of the program behind an error, whatever the library put around it.
fn behind(e: &(dyn std::error::Error + 'static)) -> Option<i64> {
    let mut at = Some(e);
    while let Some(e) = at {
        if let Some(stopped) = e.downcast_ref::<Stopped>() {
            return Some(stopped.number);
        }
        at = match e.downcast_ref::<std::io::Error>().and_then(|e| e.get_ref()) {
            Some(inside) => Some(inside),
            None => e.source(),
        };
    }
    None
}
/// Looks into an error of any type, by the first of these that fits it.
pub struct Look<'a, T>(pub &'a T);
pub trait LookError {
    fn number(&self) -> Option<i64>;
}
impl<T: std::error::Error + 'static> LookError for &&Look<'_, T> {
    fn number(&self) -> Option<i64> {
        behind(self.0)
    }
}
pub trait LookBoxed {
    fn number(&self) -> Option<i64>;
}
impl<T: std::ops::Deref<Target = E>, E: AsError + ?Sized> LookBoxed for &Look<'_, T> {
    fn number(&self) -> Option<i64> {
        behind(self.0.as_error())
    }
}
pub trait LookOther {
    fn number(&self) -> Option<i64>;
}
impl<T> LookOther for Look<'_, T> {
    fn number(&self) -> Option<i64> {
        None
    }
}
pub trait AsError {
    fn as_error(&self) -> &(dyn std::error::Error + 'static);
}
macro_rules! errors {
    ($($of:ty)*) => {$(
        impl AsError for $of {
            fn as_error(&self) -> &(dyn std::error::Error + 'static) {
                self
            }
        }
    )*};
}
errors! { dyn std::error::Error dyn std::error::Error + Send dyn std::error::Error + Send + Sync }

/// The program's own error, if that is what this one came from.
// @spec GLUE-007
pub fn own(why: Fault, number: Option<i64>) -> Fault {
    let last = open(&LAST).take();
    let number = number.or_else(|| last.filter(|last| !last.said.is_empty() && why.said.contains(&last.said)).map(|last| last.number));
    Fault { number: number.unwrap_or_default(), ..why }
}

/// Takes a value as one that lives for good. What is lent to a function of the program
/// is not used after that function is over, since it ends then.
pub unsafe fn still<A, B>(it: A) -> B {
    let made = std::mem::transmute_copy(&it);
    std::mem::forget(it);
    made
}

/// A function of the program, as long as something in the library has it.
struct Number(i64);
impl Drop for Number {
    fn drop(&mut self) {
        open(&ENDED).push(self.0);
    }
}
#[derive(Clone)]
pub struct Lent(Arc<Number>);

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "lidra")]
extern "C" {
    fn call(message: *const u8, size: usize) -> usize;
    fn reply(to: *mut u8);
}
#[cfg(target_arch = "wasm32")]
fn send(message: Vec<u8>) -> Vec<u8> {
    unsafe {
        let mut back = vec![0; call(message.as_ptr(), message.len())];
        reply(back.as_mut_ptr());
        back
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn send(message: Vec<u8>) -> Vec<u8> {
    extern "C" {
        fn free(at: *mut u8);
    }
    let (mut answer, mut size) = (std::ptr::null_mut(), 0);
    unsafe {
        lidra_ask(message.as_ptr(), message.len() as i64, &mut answer, &mut size);
        let back = std::slice::from_raw_parts(answer, size as usize).to_vec();
        free(answer);
        back
    }
}

/// One run of a function of the program. What it was lent ends with it.
struct Run(u64);
impl Run {
    fn starts() -> Run {
        static RUNS: Mutex<u64> = Mutex::new(0);
        let mut runs = open(&RUNS);
        *runs += 1;
        open(&STORE).lent.insert(*runs, Vec::new());
        if INSIDE.get() == 0 {
            GUEST.set(GUEST.get() + 1);
        }
        Run(*runs)
    }
}
impl Drop for Run {
    // @spec GLUE-011
    fn drop(&mut self) {
        let lent = open(&STORE).lent.remove(&self.0).unwrap_or_default();
        for held in lent.iter().rev().filter_map(Weak::upgrade) {
            held.ended.store(true, Ordering::Release);
            let gone = unsafe { &mut *held.it.get() }.take();
            drop(gone);
            open(&held.keeps).clear();
        }
        if INSIDE.get() == 0 {
            GUEST.set(GUEST.get() - 1);
        }
    }
}

impl Call {
    pub fn lent(&mut self) -> Lent {
        Lent(Arc::new(Number(self.number())))
    }
}

impl Lent {
    /// Runs it, with whether the library can be told of a failure, and whether what it
    /// is given is only lent. What the result points into stays for good, since the
    /// library alone knows for how long it needs that.
    // @spec GLUE-003, GLUE-006
    pub fn run<B>(&self, room: bool, lends: bool, points: bool, give: impl FnOnce(&mut Call) -> Got<()>, take: impl FnOnce(&mut Call) -> Got<B>) -> Result<B, Stopped> {
        let run = Run::starts();
        let mut c = Call::of(std::ptr::null(), vec![]);
        c.lends = lends.then_some(run.0);
        c.put(self.0.0);
        c.put(room as i64 + if cfg!(target_arch = "wasm32") { 2 } else { 0 });
        if let Err(why) = give(&mut c) {
            for place in std::mem::take(&mut c.made) {
                let gone = open(&STORE).end(place);
                drop(gone);
            }
            return Err(why.into());
        }
        c.turn = None;
        let message = std::mem::take(&mut c.out);
        // What the function does may call the library from any thread.
        let back = Turn::lends(|| send(message));
        let mut c = Call::of(back.as_ptr(), vec![]);
        c.borrows = points;
        let how = c.number();
        if how != 0 {
            let number = c.number();
            let stopped = Stopped { number, name: String::new(), said: String::from_utf8_lossy(c.bytes()).into_owned() };
            if how != 1 {
                stopped.stop();
            }
            *open(&LAST) = Some(stopped.clone());
            return Err(stopped);
        }
        let made = take(&mut c);
        if points {
            std::mem::forget(std::mem::take(&mut c.keeps));
        }
        Ok(made?)
    }
}
