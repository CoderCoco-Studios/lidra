use regex::{Captures, Regex};
use std::cell::RefCell;
#[link(wasm_import_module = "lidra")]
extern "C" { fn call(which: i32, at: *mut u8, size: i32) -> i32; fn stopped(); }
static mut ROOM: [u8; 4096] = [0; 4096];
#[no_mangle] pub extern "C" fn roomfor() -> *mut u8 { &raw mut ROOM as *mut u8 }
fn put(it: &str) -> i32 { unsafe { std::ptr::copy_nonoverlapping(it.as_ptr(), roomfor(), it.len()) }; it.len() as i32 }
struct Given(i32);
impl Given {
    fn text(&self, it: &str) -> String {
        let size = unsafe { call(self.0, roomfor(), put(it)) };
        if size < 0 { unsafe { stopped() } }
        unsafe { String::from_utf8_lossy(std::slice::from_raw_parts(roomfor(), size as usize)).into_owned() }
    }
}
thread_local! { static HELD: RefCell<Vec<*const Captures<'static>>> = RefCell::new(vec![]); static RE: Regex = Regex::new(r"(?P<y>\d+)-(\d+)").unwrap(); }
// The library lends what it found: usable only while the program's function runs.
#[no_mangle] pub extern "C" fn replace(which: i32) -> i32 {
    let it = Given(which);
    let made = RE.with(|re| re.replace_all("2026-12 and 1999-01", |found: &Captures| {
        let at = HELD.with(|all| { let mut all = all.borrow_mut(); all.push(found as *const _ as *const Captures<'static>); all.len() - 1 });
        let made = it.text(&at.to_string());
        HELD.with(|all| all.borrow_mut()[at] = std::ptr::null());
        made
    }).into_owned());
    put(&made)
}
// Called by the program's function, while `replace` still runs.
#[no_mangle] pub extern "C" fn year(at: i32) -> i32 {
    let it = HELD.with(|all| all.borrow()[at as usize]);
    if it.is_null() { return -7 }
    put(&unsafe { &*it }["y"].to_string())
}
#[no_mangle] pub extern "C" fn sort(which: i32) -> i32 {
    let it = Given(which);
    let mut all = vec!["pear", "fig", "apple"];
    all.sort_by_key(|word| it.text(word));
    put(&all.join(" "))
}
fn wait<F: std::future::Future>(it: F) -> F::Output { tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(it) }
#[no_mangle] pub extern "C" fn later() -> i32 {
    let made = wait(async {
        let slow = async { tokio::time::sleep(std::time::Duration::from_millis(30)).await; "slow" };
        let quick = async { tokio::time::sleep(std::time::Duration::from_millis(10)).await; "quick" };
        tokio::select! { it = slow => it, it = quick => it }
    });
    put(made)
}
