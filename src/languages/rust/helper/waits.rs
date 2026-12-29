
// ---- Functions that wait ----

/// Wakes the thread that waits.
struct Waker {
    woken: AtomicBool,
    thread: std::thread::Thread,
}
impl std::task::Wake for Waker {
    fn wake(self: Arc<Self>) {
        self.woken.store(true, Ordering::Release);
        self.thread.unpark();
    }
}

/// What the crate's Tokio works on, as long as the crate runs. A thread of its own drives
/// it, so that what one call started goes on while no other waits.
// @spec GLUE-015, GLUE-016
//tokio: fn tokio_here() -> &'static tokio::runtime::Runtime {
//tokio:     static HERE: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
//tokio:     HERE.get_or_init(|| {
//tokio:         let made = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("Tokio could not start");
//tokio:         #[cfg(not(target_arch = "wasm32"))]
//tokio:         std::thread::spawn(|| tokio_here().block_on(std::future::pending::<()>()));
//tokio:         made
//tokio:     })
//tokio: }

/// Works on something until it is there.
// @spec GLUE-014, GLUE-017
pub fn wait<F: std::future::Future>(c: &mut Call, it: F) -> Got<F::Output> {
    // Other calls may go on meanwhile, unless that would put something on two threads.
    if c.changing.is_empty() && c.given.iter().all(|held| held.shared) {
        c.turn = None;
    }
    let mut it = std::pin::pin!(it);
    //tokio: #[cfg(target_arch = "wasm32")]
    //tokio: return if tokio::runtime::Handle::try_current().is_ok() { Err(fault("Waits", "this waits inside another call that waits, which a sealed crate cannot")) } else { Ok(tokio_here().block_on(it)) };
    //tokio: let _here = tokio_here().enter();
    let waker = Arc::new(Waker { woken: AtomicBool::new(false), thread: std::thread::current() });
    let wakes = std::task::Waker::from(waker.clone());
    let mut with = std::task::Context::from_waker(&wakes);
    loop {
        if let std::task::Poll::Ready(made) = it.as_mut().poll(&mut with) {
            return Ok(made);
        }
        while !waker.woken.swap(false, Ordering::Acquire) {
            if cfg!(target_arch = "wasm32") {
                return Err(fault("Deadlock", "it waits for something that cannot come"));
            }
            std::thread::park();
        }
    }
}

//stream: /// Reads to its end what gives one thing after another.
//stream: pub async fn read_all<S: futures_core::Stream>(it: S) -> Vec<S::Item> {
//stream:     let mut it = std::pin::pin!(it);
//stream:     let mut all = Vec::new();
//stream:     while let Some(one) = std::future::poll_fn(|c| it.as_mut().poll_next(c)).await {
//stream:         all.push(one);
//stream:     }
//stream:     all
//stream: }
