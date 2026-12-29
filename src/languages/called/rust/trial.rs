
/// Sends values through the package and back, for `lidra export`.
fn main() {
    let values = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut count = 0;
    for line in values.lines() {
        let (at, given) = line.split_once(' ').unwrap();
        let bytes: Vec<u8> = (0..given.len() / 2).map(|at| u8::from_str_radix(&given[at * 2..at * 2 + 2], 16).unwrap()).collect();
        // A value that breaks a rule of its type has no way through.
        let Some(made) = tried(at.parse().unwrap(), &bytes) else { continue };
        let made: String = made.iter().map(|byte| format!("{byte:02x}")).collect();
        if made != given {
            println!("{line}\n{made}");
            std::process::exit(1);
        }
        count += 1;
    }
    println!("{count}");
}
