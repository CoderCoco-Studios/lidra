use prices::{in_cents, keep_those, total, Line, Order};

fn main() {
    let tea = Line { name: "Tea".into(), price: "2.50".into(), count: 3 };
    let milk = Line { name: "Milk".into(), price: "1000.50".into(), count: 1 };

    let order = Order { lines: vec![tea.clone()], code: Some("TEN".into()) };
    println!("{}", total(&order).unwrap());

    let order = Order { lines: vec![tea.clone()], code: Some("HALF".into()) };
    if let Err(error) = total(&order) {
        println!("{} | {}", error.code, error);
    }

    println!("{} {}", in_cents(9, None), in_cents(9, Some(1000)));

    let bug = std::panic::catch_unwind(|| in_cents(i64::MAX, None)).unwrap_err();
    println!("{}", bug.downcast_ref::<String>().unwrap());

    let kept = keep_those(&[tea, milk], |line| line.count > 1);
    println!("{:?}", kept);
}
