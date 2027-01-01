// A program that uses the crate as a person would.
use prices::{beside, check_all, deep, keep_those, oldest, total, twice, wait_forever, Line, NoSuchCode, Order, Spoiled, MOST_LINES, SAMPLES};
use std::cell::Cell;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

fn line(name: &str, price: &str, count: i64) -> Line {
    Line { name: name.into(), price: price.into(), count }
}

fn order(lines: &[Line], code: Option<&str>) -> Order {
    Order { lines: lines.to_vec(), code: code.map(String::from) }
}

/// The words of the panic that a call ends with.
fn panics<T>(call: impl FnOnce() -> T) -> String {
    let why = catch_unwind(AssertUnwindSafe(call)).err().expect("it did not panic");
    why.downcast_ref::<String>().cloned().or(why.downcast_ref::<&str>().map(|why| why.to_string())).unwrap()
}

struct Mine(i64);

fn memory() -> usize {
    std::fs::read_to_string("/proc/self/statm").map_or(0, |said| said.split(' ').nth(1).unwrap().parse::<usize>().unwrap() * 4096)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    std::panic::set_hook(Box::new(|_| {}));
    let (tea, milk) = (line("Tea 🍵", "2.50", 3), line("Milk", "1000.5", 1));
    let both = [tea.clone(), milk.clone()];

    assert_eq!(total(&order(&[tea.clone()], Some("TEN")))?, "6.75");
    assert_eq!(total(&order(&[tea.clone()], None))?, "7.5");
    let why = total(&order(&[], Some("🍵"))).unwrap_err();
    assert_eq!((why.code.as_str(), why.to_string().as_str()), ("🍵", "No offer has the code 🍵."));
    assert_eq!(why, NoSuchCode::new("🍵".into()));
    assert_eq!((twice(21, None), twice(21, Some(3))), (42, 63));
    assert_eq!(panics(|| twice(1 << 62, Some(5000))), "prices.lid:42:50: n * times is too big for an Int\n  module Prices: Work out what an order costs.");
    assert!(panics(wait_forever).contains("every task is waiting"));
    assert_eq!(panics(|| total(&order(&[line("Tea", "2,50", 1)], None))), "what it was given is not a Decimal such as 2.50, of at most 34 digits");

    // Functions that the library is given.
    let mut seen = Vec::new();
    let kept = keep_those(&both, |line| {
        let cheap = total(&order(&[line.clone()], None)).unwrap().len() < 5;
        seen.push(line.name);
        cheap
    });
    assert_eq!((kept, seen), (vec![line("Tea 🍵", "2.5", 3)], vec!["Tea 🍵".to_string(), "Milk".into()]));
    let why = catch_unwind(AssertUnwindSafe(|| keep_those(&both, |_| resume_unwind(Box::new(Mine(7)))))).unwrap_err();
    assert_eq!(why.downcast_ref::<Mine>().unwrap().0, 7);
    assert!(panics(|| keep_those(&both, |_| twice(1 << 62, None) > 0)).contains("too big"));
    check_all(&both, |_| Ok(()))?;
    let why = check_all(&both, |line| if line.name == "Milk" { Err(Spoiled::new(line, 3)) } else { Ok(()) }).unwrap_err();
    assert_eq!((why.line.name.as_str(), why.days, why.to_string().as_str()), ("Milk", 3, "It is 3 days too old."));
    let asked = Cell::new(0);
    let prices = beside(&vec![tea.clone(); 20], |line| {
        asked.set(asked.get() + 1);
        Ok(line.price)
    })?;
    assert_eq!((prices, asked.get()), (vec!["7.5".to_string(); 20], 20));
    assert_eq!(beside(&both, |line| Err(Spoiled::new(line, 1))).unwrap_err().days, 1);

    assert_eq!((oldest(None, None), oldest(None, Some(&milk))), (None, Some(milk.clone())));
    assert_eq!((MOST_LINES, SAMPLES[0].name.as_str()), (100, "Tea"));

    // Threads with little room, all at once.
    let threads: Vec<_> = (0..8).map(|_| std::thread::Builder::new().stack_size(64 * 1024).spawn(|| (0..200).map(|_| deep(9999)).sum::<i64>()).unwrap()).collect();
    assert_eq!(threads.into_iter().map(|thread| thread.join().unwrap()).sum::<i64>(), 8 * 200 * 9999);
    assert!(panics(|| deep(10001)).contains("deep calls itself more than 10,000 calls deep"));

    // Calls that were cut short leave nothing behind.
    let cut = || {
        catch_unwind(AssertUnwindSafe(|| keep_those(&both, |_| resume_unwind(Box::new(Mine(7)))))).unwrap_err();
        panics(|| twice(1 << 62, None));
    };
    (0..1000).for_each(|_| cut());
    let before = memory();
    (0..40000).for_each(|_| cut());
    assert!(memory() < before + (1 << 20), "{} bytes stayed behind", memory() - before);
    println!("all is well");
    Ok(())
}
