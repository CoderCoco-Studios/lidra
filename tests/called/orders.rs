// Hands access to a library, from Rust.
use orders::*;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all("shop")?;
    let files = Files::ALL.inside("shop");
    save("one.txt", &["Tea".into(), "Milk".into()], &files)?;
    assert_eq!(std::fs::read_to_string("shop/one.txt")?, "Tea\nMilk");
    assert_eq!(load("shop/one.txt", &Files::ALL)?, ["Tea", "Milk"]);
    assert_eq!(load("one.txt", &Files::ALL.inside(".").inside("shop"))?, ["Tea", "Milk"]);
    // A function with two errors has a type for them, with no others in it.
    match load("two.txt", &files).unwrap_err() {
        LoadError::Missing(why) => assert_eq!((why.name.as_str(), why.to_string().as_str()), ("two.txt", "There is no order two.txt.")),
        LoadError::FileError(why) => panic!("{why}"),
    }
    let why = load("../main.rs", &files).unwrap_err();
    assert_eq!(why.to_string(), "../main.rs could not be used: it is outside the folder shop.");
    assert!(matches!(why, LoadError::FileError(it) if it.name == "../main.rs"));

    // Calls wait at the same time.
    let (asked, start) = (AtomicUsize::new(0), Instant::now());
    std::thread::scope(|scope| {
        for _ in 0..20 {
            scope.spawn(|| {
                let done = wait_for("0.05", &Clock::ALL, |done| {
                    asked.fetch_add(1, Ordering::Relaxed);
                    done < 4
                });
                assert_eq!(done, 4);
            });
        }
    });
    assert_eq!(asked.into_inner(), 100);
    assert!(start.elapsed() < Duration::from_secs(2));

    // This program answers what the library asks for.
    let server = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = format!("http://{}/", server.local_addr()?);
    let answers = std::thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        let _ = stream.read(&mut [0; 4096]).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello").unwrap();
    });
    assert_eq!(fetch(&address, &Network::ALL.only(&address))?, "hello");
    answers.join().unwrap();
    assert!(fetch(&address, &Network::ALL.only("http://127.0.0.2/")).is_err());

    assert_eq!(count_words("a b c", &Programs::ALL.only("wc"))?, "3");
    assert!(count_words("a", &Programs::ALL.only("ls")).is_err());
    std::env::set_var("SHOP", "corner");
    assert_eq!(setting("SHOP", &Settings::ALL), "corner 0");
    assert!(dice(&Random::ALL));
    assert_eq!(greet(&Terminal::ALL), "Ann");
    println!("all is well");
    Ok(())
}
