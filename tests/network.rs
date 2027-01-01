//! Asking and answering over the network: docs/intent/outside.

mod common;
use common::*;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A server on this machine that gives each request to a function, and notes it.
struct Server {
    port: u16,
    heard: Arc<Mutex<Vec<String>>>,
}

/// Reads up to the end of a request, its body included.
fn request(stream: &mut TcpStream) -> String {
    let mut got = Vec::new();
    let mut room = [0; 65536];
    loop {
        let size = stream.read(&mut room).unwrap_or(0);
        got.extend_from_slice(&room[..size]);
        let text = String::from_utf8_lossy(&got).into_owned();
        let whole = text.find("\r\n\r\n").map(|at| at + 4 + text.to_lowercase().split("content-length: ").nth(1).map_or(0, |rest| rest.lines().next().unwrap().parse::<usize>().unwrap()));
        if size == 0 || whole.is_some_and(|whole| got.len() >= whole) {
            return text;
        }
    }
}

fn server(answer: impl Fn(&str, &mut TcpStream) + Send + Sync + 'static) -> Server {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let (port, heard, answer) = (door.local_addr().unwrap().port(), Arc::new(Mutex::new(vec![])), Arc::new(answer));
    let notes = heard.clone();
    std::thread::spawn(move || {
        for stream in door.incoming() {
            let (mut stream, notes, answer) = (stream.unwrap(), notes.clone(), answer.clone());
            std::thread::spawn(move || {
                let text = request(&mut stream);
                notes.lock().unwrap().push(text.clone());
                answer(&text, &mut stream);
            });
        }
    });
    Server { port, heard }
}

fn send(stream: &mut TcpStream, status: &str, headers: &str, body: &[u8]) {
    let _ = stream.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n", body.len()).as_bytes());
    let _ = stream.write_all(body);
}

/// Builds a program from what follows `TOP`, and gives its folder.
fn built(code: &str) -> Folder {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = folder.lidra(&["build", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{code}");
    folder
}

fn program(folder: &Folder) -> Command {
    let mut command = Command::new(folder.0.join("try"));
    command.current_dir(&folder.0).stdin(Stdio::null()).env("NO_PROXY", "*").env("no_proxy", "*");
    command
}

/// What a program prints when it runs well.
fn said(folder: &Folder) -> String {
    let ran = ran(&mut program(folder));
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    ran.out
}

const TRIED: &str = r#"fn tried<R>(t: system.Terminal, name: Text, do: fn() -> R fails NetworkError) {
  match do() {
    _ => t.print("{name}: well")
    NetworkError(status, why) => {
      const code = match status {
        Some(code) => code.to_text()
        None => "none"
      }
      t.print("{name}: {code}, {why}")
    }
  }
}
"#;

// @spec OUT-001
#[test]
fn asks_for_text() {
    let server = server(|asked, stream| match asked.split(' ').nth(1).unwrap() {
        "/hé" | "/h%C3%A9" => send(stream, "200 OK", "", "héllo".as_bytes()),
        "/send" => send(stream, "201 Created", "", asked.split("\r\n\r\n").nth(1).unwrap().as_bytes()),
        "/moved" => send(stream, "302 Found", "Location: /h%C3%A9\r\n", b""),
        "/round" => send(stream, "302 Found", "Location: /round\r\n", b""),
        "/bad" => send(stream, "200 OK", "", b"\xff"),
        "/none" => send(stream, "404 Not Found", "", b"no such page"),
        _ => {}
    });
    let free = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let at = format!("http://127.0.0.1:{}", server.port);
    let folder = built(&format!(
        r#"{TRIED}fn run(t: system.Terminal, net: system.Network) fails NetworkError {{
  t.print(try net.get("{at}/h%C3%A9"))
  t.print(try net.post(address: "{at}/send", body: "bödy"))
  t.print(try net.get("{at}/moved"))
  tried(t, name: "round", do: fn() {{ try net.get("{at}/round") }})
  tried(t, name: "bad", do: fn() {{ try net.get("{at}/bad") }})
  tried(t, name: "none", do: fn() {{ try net.get("{at}/none") }})
  tried(t, name: "silent", do: fn() {{ try net.get("{at}/silent") }})
  tried(t, name: "nobody", do: fn() {{ try net.get("http://127.0.0.1:{free}/") }})
  tried(t, name: "no host", do: fn() {{ try net.get("http://no-such-host.invalid/") }})
  tried(t, name: "file", do: fn() {{ try net.get("file:///etc/passwd") }})
  tried(t, name: "name", do: fn() {{ try net.get("http://me:secret@127.0.0.1/") }})
  tried(t, name: "space", do: fn() {{ try net.get("http://127.0.0.1/a b") }})
}}

fn main(t: system.Terminal, net: system.Network) exits 1 {{
  match run(t, net) {{
    NetworkError as problem => system.exit(1, saying: problem.message)
  }}
}}
"#
    ));
    assert_eq!(
        said(&folder),
        "héllo
bödy
héllo
round: none, it leads from one address to the next without end
bad: 200, it is not UTF-8 text
none: 404, it answered 404, not found
silent: none, it closed the line without an answer
nobody: none, nothing answers there
no host: none, no machine has that name
file: none, that is not an http or https address
name: none, an address may not hold a name or a password
space: none, an address may not hold a space
"
    );
    let heard = server.heard.lock().unwrap();
    assert!(heard[1].starts_with("POST /send HTTP/1.1\r\n") && heard[1].to_lowercase().contains("content-type: text/plain; charset=utf-8\r\n"), "{}", heard[1]);
}

// @spec OUT-002
#[test]
fn asks_with_any_method_and_headers() {
    let server = server(|asked, stream| {
        if asked.starts_with("HEAD") {
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\n");
        } else {
            send(stream, "418 No", "X-One: a\r\nx-one: b\r\nX-Two:  c \r\n", b"\xff\x00")
        }
    });
    let at = format!("http://127.0.0.1:{}", server.port);
    let folder = built(&format!(
        r#"{TRIED}fn run(t: system.Terminal, net: system.Network) fails NetworkError {{
  const asked = Request.to(address: "{at}/x", method: "PUT", headers: ["X-Mine": "yes", "User-Agent": "me"], body: "ab".bytes)
  const answer = try net.ask(asked)
  const one = answer.headers["x-one"] else ""
  const two = answer.headers["x-two"] else ""
  t.print("{{answer.status}} {{answer.body.to_hex()}} {{one}} {{two}}")
  const head = try net.ask(Request.to(address: "{at}/y", method: "HEAD"))
  t.print("{{head.status}} {{head.body.count}}")
  tried(t, name: "header", do: fn() {{ try net.ask(Request.to(address: "{at}/z", headers: ["a": "b\nc: d"])) }})
  tried(t, name: "method", do: fn() {{ try net.ask(Request.to(address: "{at}/z", method: "GET /")) }})
}}

fn main(t: system.Terminal, net: system.Network) exits 1 {{
  match run(t, net) {{
    NetworkError as problem => system.exit(1, saying: problem.message)
  }}
}}
"#
    ));
    assert_eq!(said(&folder), "418 ff00 a, b c\n200 0\nheader: none, a header may not hold a line break\nmethod: none, that is not a method\n");
    let heard = server.heard.lock().unwrap();
    assert!(heard[0].starts_with("PUT /x HTTP/1.1\r\n") && heard[0].ends_with("\r\n\r\nab"), "{}", heard[0]);
    assert!(heard[0].contains("X-Mine: yes\r\n") && heard[0].contains("User-Agent: me\r\n") && !heard[0].to_lowercase().contains("content-type"), "{}", heard[0]);
    assert_eq!(heard.len(), 2);
}

// @spec OUT-003
#[test]
#[cfg(unix)]
fn trusts_no_unknown_certificate() {
    let folder = Folder::new();
    let made = Command::new("openssl").current_dir(&folder.0).args(["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", "key", "-out", "cert", "-days", "2", "-subj", "/CN=localhost"]).stderr(Stdio::null()).status().unwrap();
    assert!(made.success());
    let port = free_port();
    let _server = Ended(Command::new("openssl").current_dir(&folder.0).args(["s_server", "-www", "-key", "key", "-cert", "cert", "-accept", &port.to_string()]).stdout(Stdio::null()).stderr(Stdio::null()).stdin(Stdio::null()).spawn().unwrap());
    drop(reached(port));
    let folder = built(&format!("{TRIED}fn main(t: system.Terminal, net: system.Network) {{ tried(t, name: \"a\", do: fn() {{ try net.get(\"https://localhost:{port}/\") }}) }}\n"));
    assert_eq!(said(&folder), "a: none, its certificate is not one that this system trusts\n");
}

/// A program that ends with the test.
struct Ended(Child);

impl Drop for Ended {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// A line to a program that may still be starting.
fn reached(port: u16) -> TcpStream {
    for _ in 0..200 {
        if let Ok(stream) = TcpStream::connect(("127.0.0.1", port)) {
            stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
            return stream;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    panic!("nothing listens on {port}");
}

// @spec OUT-004, STR-070
#[test]
fn reaches_only_what_it_may() {
    let other = server(|_, stream| send(stream, "200 OK", "", b"secret"));
    let there = format!("http://localhost:{}/", other.port);
    let to = there.clone();
    let first = server(move |_, stream| send(stream, "302 Found", &format!("Location: {to}\r\n"), b""));
    let folder = built(&format!(
        r#"{TRIED}fn run(t: system.Terminal, net: system.Network) fails NetworkError {{
  const here = net.only("127.0.0.1")
  tried(t, name: "moved", do: fn() {{ try here.get("http://127.0.0.1:{first}/") }})
  tried(t, name: "other", do: fn() {{ try here.get("{there}") }})
  tried(t, name: "inside", do: fn() {{ try here.only("localhost").get("{there}") }})
  tried(t, name: "port", do: fn() {{ try net.only("localhost:1").get("{there}") }})
  tried(t, name: "line", do: fn() {{ try with line = here.connect("ws://localhost:{other}/") {{ try line.send("x") }} }})
  t.print(try net.only("LocalHost:{other}").get("{there}"))
}}

fn main(t: system.Terminal, net: system.Network) exits 1 {{
  match run(t, net) {{
    NetworkError as problem => system.exit(1, saying: problem.message)
  }}
}}
"#,
        first = first.port,
        other = other.port
    ));
    let only = "none, only 127.0.0.1 may be reached here";
    assert_eq!(said(&folder), format!("moved: {only}\nother: {only}\ninside: none, nothing may be reached here\nport: none, only localhost:1 may be reached here\nline: {only}\nsecret\n"));
    assert_eq!(other.heard.lock().unwrap().len(), 1);
}

// @spec OUT-002, OUT-004
#[test]
fn keeps_secrets_from_the_next_host() {
    let other = server(|_, stream| send(stream, "200 OK", "", b"done"));
    let to = format!("http://localhost:{}/", other.port);
    let first = server(move |asked, stream| if asked.contains(" /same ") { send(stream, "200 OK", "", b"") } else if asked.starts_with("PUT") { send(stream, "307 No", "Location: /same\r\n", b"") } else { send(stream, "303 No", &format!("Location: {to}\r\n"), b"") });
    let folder = built(&format!(
        r#"fn run(t: system.Terminal, net: system.Network) fails NetworkError {{
  const one = try net.ask(Request.to(address: "http://127.0.0.1:{port}/", method: "POST", headers: ["Authorization": "me", "X-Key": "me"], body: "me".bytes))
  const two = try net.ask(Request.to(address: "http://127.0.0.1:{port}/", method: "PUT", headers: ["Authorization": "me"], body: "me".bytes))
  t.print("{{one.status}} {{two.status}}")
}}

fn main(t: system.Terminal, net: system.Network) exits 1 {{
  match run(t, net) {{
    NetworkError as problem => system.exit(1, saying: problem.message)
  }}
}}
"#,
        port = first.port
    ));
    assert_eq!(said(&folder), "200 200\n");
    let heard = other.heard.lock().unwrap();
    assert!(heard[0].starts_with("GET / ") && !heard[0].contains("me\r\n") && !heard[0].ends_with("me"), "{}", heard[0]);
    let heard = first.heard.lock().unwrap();
    assert!(heard[2].starts_with("PUT /same ") && heard[2].contains("Authorization: me\r\n") && heard[2].ends_with("me"), "{}", heard[2]);
}

// @spec OUT-005
#[test]
fn passes_a_large_answer_on_as_it_comes() {
    let folder = Folder::new();
    let file = folder.0.join("big");
    let seen = file.clone();
    let server = server(move |asked, stream| {
        if asked.contains("/none") {
            return send(stream, "404 No", "", b"no such page");
        }
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2000000\r\n\r\n");
        let _ = stream.write_all(&[b'a'; 1000000]);
        // The rest is sent once the start is in the file.
        let start = Instant::now();
        while fs::metadata(&seen).map_or(0, |about| about.len()) < 900000 && start.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(5));
        }
        if start.elapsed() < Duration::from_secs(10) {
            let _ = stream.write_all(&[b'b'; 1000000]);
        }
    });
    let port = server.port;
    folder.write(
        "try.lid",
        format!(
            r#"{TOP}{TRIED}fn run(t: system.Terminal, net: system.Network, files: system.Files) fails NetworkError, FileError {{
  try with file = files.create("big") {{ try net.download(address: "http://127.0.0.1:{port}/", into: file) }}
  try with file = files.create("small") {{ tried(t, name: "none", do: fn() {{
    match net.download(address: "http://127.0.0.1:{port}/none", into: file) {{
      FileError => {{}}
      NetworkError as problem => fail problem
    }}
  }}) }}
}}

fn main(t: system.Terminal, net: system.Network, files: system.Files) exits 1 {{
  match run(t, net, files) {{
    NetworkError | FileError as problem => system.exit(1, saying: problem.message)
  }}
}}
"#
        ),
    );
    assert_eq!(folder.lidra(&["build", "try.lid"]).err, "");
    assert_eq!(said(&folder), "none: 404, it answered 404, not found\n");
    let made = fs::read(file).unwrap();
    assert!(made.len() == 2000000 && made[999999] == b'a' && made[1000000] == b'b');
    assert_eq!(fs::read(folder.0.join("small")).unwrap(), b"");
}

/// The words that a WebSocket server proves itself with: a SHA-1 in base64.
fn proof(asked: &str) -> String {
    let key = asked.lines().find_map(|line| line.strip_prefix("Sec-WebSocket-Key: ")).unwrap().trim();
    let mut all = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").into_bytes();
    let bits = all.len() as u64 * 8;
    all.push(0x80);
    while all.len() % 64 != 56 {
        all.push(0);
    }
    all.extend(bits.to_be_bytes());
    let mut sum = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    for part in all.chunks(64) {
        let mut words: Vec<u32> = part.chunks(4).map(|four| u32::from_be_bytes(four.try_into().unwrap())).collect();
        for at in 16..80 {
            words.push((words[at - 3] ^ words[at - 8] ^ words[at - 14] ^ words[at - 16]).rotate_left(1));
        }
        let [mut a, mut b, mut c, mut d, mut e] = sum;
        for (at, word) in words.iter().enumerate() {
            let (mixed, more) = match at / 20 {
                0 => ((b & c) | (!b & d), 0x5a827999),
                1 => (b ^ c ^ d, 0x6ed9eba1),
                2 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
                _ => (b ^ c ^ d, 0xca62c1d6),
            };
            let next = a.rotate_left(5).wrapping_add(mixed).wrapping_add(e).wrapping_add(more).wrapping_add(*word);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, next);
        }
        for (all, one) in sum.iter_mut().zip([a, b, c, d, e]) {
            *all = all.wrapping_add(one);
        }
    }
    let bytes: Vec<u8> = sum.iter().flat_map(|word| word.to_be_bytes()).collect();
    let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut made = String::new();
    for three in bytes.chunks(3) {
        let whole = three.iter().fold(0u32, |all, byte| all << 8 | *byte as u32) << (8 * (3 - three.len()));
        for at in 0..4 {
            made.push(if at <= three.len() { letters[(whole >> (18 - 6 * at)) as usize & 63] as char } else { '=' });
        }
    }
    made
}

/// Reads one frame from a client: its first byte and what it says.
fn frame(stream: &mut TcpStream) -> (u8, Vec<u8>) {
    let mut head = [0; 6];
    stream.read_exact(&mut head).unwrap();
    assert!(head[1] & 0x80 != 0 && head[1] & 0x7f < 126);
    let mut what = vec![0; (head[1] & 0x7f) as usize];
    stream.read_exact(&mut what).unwrap();
    (head[0], what.iter().enumerate().map(|(at, byte)| byte ^ head[2 + at % 4]).collect())
}

// @spec OUT-006
#[test]
fn keeps_a_line_open() {
    let server = server(|asked, stream| {
        if asked.contains("/plain") {
            return send(stream, "200 OK", "", b"no");
        }
        let proof = if asked.contains("/liar") { "AAAA".into() } else { proof(asked) };
        stream.write_all(format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {proof}\r\n\r\n").as_bytes()).unwrap();
        if asked.contains("/liar") {
            return;
        }
        assert_eq!(frame(stream), (0x81, "hé".as_bytes().to_vec()));
        // In two parts, with a question in between.
        stream.write_all(b"\x01\x02he\x89\x01p\x80\x03llo").unwrap();
        assert_eq!(frame(stream), (0x8a, b"p".to_vec()));
        let mut large = vec![0x81, 127, 0, 0, 0, 0, 0, 1, 0x11, 0x70];
        large.extend([b'x'; 70000]);
        stream.write_all(&large).unwrap();
        if asked.contains("/bad") {
            stream.write_all(b"\x81\x01\xff").unwrap();
            let _ = stream.read(&mut [0; 100]);
            return;
        }
        stream.write_all(b"\x88\x02\x03\xe8").unwrap();
        assert_eq!(frame(stream), (0x88, vec![3, 0xe8]));
    });
    let folder = built(&format!(
        r#"{TRIED}fn talk(t: system.Terminal, net: system.Network, name: Text) fails NetworkError {{
  try with line = net.connect("ws://127.0.0.1:{}/{{name}}") {{
    try line.send("hé")
    for message in try line.messages() {{
      const start = message.characters.take(9).join("")
      t.print("{{start}} {{message.bytes.count}}")
    }}
  }}
}}
fn run(t: system.Terminal, net: system.Network) fails NetworkError {{
  try talk(t, net, name: "well")
  tried(t, name: "bad", do: fn() {{ try talk(t, net, name: "bad") }})
  tried(t, name: "plain", do: fn() {{ try talk(t, net, name: "plain") }})
  tried(t, name: "liar", do: fn() {{ try talk(t, net, name: "liar") }})
}}

fn main(t: system.Terminal, net: system.Network) exits 1 {{
  match run(t, net) {{
    NetworkError as problem => system.exit(1, saying: problem.message)
  }}
}}
"#,
        server.port
    ));
    let two = "hello 5\nxxxxxxxxx 70000\n";
    // Windows itself ends a line that sends what is no text.
    let bad = if cfg!(windows) { "the line broke" } else { "what it sent is not UTF-8 text" };
    assert_eq!(said(&folder), format!("{two}{two}bad: none, {bad}\nplain: 200, it does not keep a line open\nliar: none, it does not keep a line open\n"));
}

// @spec OUT-007
#[test]
#[cfg(unix)]
fn says_what_to_install() {
    let folder = Folder::with("try.lid", format!("{TOP}fn run(t: system.Terminal, net: system.Network) fails NetworkError {{\n  t.print(\"begins\")\n  t.print(try net.get(\"http://localhost/\"))\n}}\n\nfn main(t: system.Terminal, net: system.Network) exits 1 {{\n  match run(t, net) {{\n    NetworkError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    // Stands before what opens libraries, and finds none.
    folder.write("none.c", "void *dlopen(const char *name, int how) { return 0; }\n");
    assert_eq!(ran(Command::new("clang").current_dir(&folder.0).args(["-shared", "-fPIC", "none.c", "-o", "none.so"])).code, 0);
    let ran = ran(program(&folder).env(if cfg!(target_os = "macos") { "DYLD_INSERT_LIBRARIES" } else { "LD_PRELOAD" }, folder.0.join("none.so")));
    assert_eq!((ran.code, ran.out.as_str()), (1, ""));
    assert!(ran.err.starts_with("This program reaches the network through libcurl, which is not on this system. Install the package "), "{}", ran.err);
}

// @spec OUT-008
#[test]
fn stops_waiting_when_time_is_up() {
    let server = server(|asked, stream| {
        if asked.contains("Upgrade") {
            let proof = proof(asked);
            stream.write_all(format!("HTTP/1.1 101 Yes\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {proof}\r\n\r\n").as_bytes()).unwrap();
        }
        std::thread::sleep(Duration::from_secs(60));
    });
    let folder = built(&format!(
        r#"fn limited<R>(t: system.Terminal, clock: system.Clock, do: fn() -> R fails NetworkError) {{
  match clock.within(limit: 200.milliseconds, do) {{
    _ => t.print("done")
    TooSlow => t.print("too slow")
    NetworkError as problem => t.print(problem.message)
  }}
}}
fn wait(net: system.Network) fails NetworkError {{
  try with line = net.connect("ws://127.0.0.1:{port}/") {{
    for message in try line.messages() {{ try line.send(message) }}
  }}
}}
fn main(t: system.Terminal, net: system.Network, clock: system.Clock) {{
  limited(t, clock, do: fn() {{ try net.get("http://127.0.0.1:{port}/") }})
  limited(t, clock, do: fn() {{ try wait(net) }})
}}
"#,
        port = server.port
    ));
    let start = Instant::now();
    assert_eq!(said(&folder), "too slow\ntoo slow\n");
    assert!(start.elapsed() < Duration::from_secs(20));
}

// ---- Answering ----

const SITE: &str = r#"fn answer(request: Request) -> Answer {
  match request.path {
    "/hello/{name}" => Answer.text("Hello, {name}!")
    "/echo" => Answer(status: 201, headers: ["X-Method": request.method], body: request.body)
    "/asked" => Answer.text([request.address, request.query["a b"] else "", request.headers["x-one"] else ""].join(" "))
    _ => Answer.none()
  }
}
"#;

fn serving(code: &str) -> (Folder, Ended, u16) {
    let port = free_port();
    let folder = built(&code.replace("PORT", &port.to_string()));
    let child = Ended(program(&folder).stdout(Stdio::piped()).spawn().unwrap());
    drop(reached(port));
    (folder, child, port)
}

/// What comes back on one line, until the server closes it.
fn heard(port: u16, asked: &[u8]) -> String {
    let mut stream = reached(port);
    let _ = stream.write_all(asked);
    let mut made = Vec::new();
    let _ = stream.read_to_end(&mut made);
    String::from_utf8_lossy(&made).into_owned()
}

fn body(answer: &str) -> &str {
    answer.split_once("\r\n\r\n").map_or("", |(_, body)| body)
}

// @spec OUT-010, OUT-011
#[test]
fn answers_what_is_asked() {
    let (_folder, _child, port) = serving(&format!("{SITE}fn run(net: system.Network) fails NetworkError {{ try net.serve(port: PORT, answer, largest: 1000) }}

fn main(net: system.Network) exits 1 {{
  match run(net) {{
    NetworkError as problem => system.exit(1, saying: problem.message)
  }}
}}\n"));
    let get = |path: &str| heard(port, format!("GET {path} HTTP/1.1\r\nHost: here\r\nX-One: 1\r\nConnection: close\r\n\r\n").as_bytes());
    let hello = get("/hello/J%C3%B6");
    assert!(hello.starts_with("HTTP/1.1 200 OK\r\n") && hello.to_lowercase().contains("content-type: text/plain; charset=utf-8\r\n"), "{hello}");
    assert_eq!(body(&hello), "Hello, Jö!");
    assert!(get("/no").starts_with("HTTP/1.1 404 Not Found\r\n"));
    assert_eq!(body(&get("/asked?a+b=%26x&c")), "http://here/asked?a+b=%26x&c &x 1");
    let echo = heard(port, b"POST /echo HTTP/1.1\r\nHost: a\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc");
    assert!(echo.starts_with("HTTP/1.1 201 Created\r\n") && echo.contains("X-Method: POST\r\n"), "{echo}");
    assert_eq!(body(&echo), "abc");
    // In pieces, once the server has said that it may be sent.
    let parts = heard(port, b"POST /echo HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked\r\nExpect: 100-continue\r\nConnection: close\r\n\r\n3;x=y\r\nabc\r\nA\r\n0123456789\r\n0\r\nT: x\r\n\r\n");
    assert!(parts.starts_with("HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 201 Created\r\n") && parts.ends_with("\r\n\r\nabc0123456789"), "{parts}");
    // Two on one line, sent at once, and no body for the first.
    let two = heard(port, b"HEAD /hello/a HTTP/1.1\r\nHost: a\r\n\r\nGET /hello/b HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n");
    assert_eq!((two.matches("HTTP/1.1 200 OK").count(), two.matches("Hello").count()), (2, 1), "{two}");
    assert!(two.contains("Content-Length: 9\r\n") && two.ends_with("Hello, b!"), "{two}");
    for bad in [
        "hello\r\n\r\n",
        "GET / HTTP/1.1\r\n\r\n",
        "GET / HTTP/1.1\r\nHost: a\r\nHost: b\r\n\r\n",
        "GET / HTTP/1.1\r\nHost: a\r\nA : b\r\n\r\n",
        "GET / HTTP/1.1\r\nHost: a\r\n b\r\n\r\n",
        "POST / HTTP/1.1\r\nHost: a\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab",
        "POST / HTTP/1.1\r\nHost: a\r\nContent-Length: -1\r\n\r\n",
        "POST / HTTP/1.1\r\nHost: a\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
        "POST / HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked\r\n\r\nx\r\n",
        "GET /\u{1} HTTP/1.1\r\nHost: a\r\n\r\n",
    ] {
        let said = heard(port, bad.as_bytes());
        assert!(said.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{bad:?} {said}");
    }
    for large in ["POST /echo HTTP/1.1\r\nHost: a\r\nContent-Length: 1001\r\n\r\n", "POST /echo HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked\r\n\r\n3e9\r\n"] {
        assert!(heard(port, large.as_bytes()).starts_with("HTTP/1.1 413 "), "{large:?}");
    }
    assert!(heard(port, format!("GET / HTTP/1.1\r\nHost: a\r\nA: {}\r\n\r\n", "x".repeat(70000)).as_bytes()).starts_with("HTTP/1.1 431 "));
    #[cfg(target_os = "linux")]
    assert_eq!(listens(port), ["0100007F"]);
}

/// The addresses that this port is listened to on.
#[cfg(target_os = "linux")]
fn listens(port: u16) -> Vec<String> {
    let all = fs::read_to_string("/proc/net/tcp").unwrap() + &fs::read_to_string("/proc/net/tcp6").unwrap_or_default();
    let of = |line: &str| {
        let mut parts = line.split_whitespace().skip(1);
        let (address, at) = parts.next()?.split_once(':')?;
        (parts.nth(1)? == "0A" && at == format!("{port:04X}")).then(|| address.to_string())
    };
    all.lines().filter_map(of).collect()
}

// @spec OUT-010
#[test]
fn answers_several_at_once_and_anyone_if_told() {
    let code = r#"fn run(net: system.Network, clock: system.Clock) fails NetworkError {
  try net.serve(
    port: PORT,
    answer: fn(_) {
      clock.wait(400.milliseconds)
      Answer.text("done")
    },
    to: Everyone,
    at_once: 4,
  )
}

fn main(net: system.Network, clock: system.Clock) exits 1 {
  match run(net, clock) {
    NetworkError as problem => system.exit(1, saying: problem.message)
  }
}
"#;
    let (_folder, _child, port) = serving(code);
    let start = Instant::now();
    let all = |count: usize| {
        let asks: Vec<_> = (0..count).map(|_| std::thread::spawn(move || heard(port, b"GET / HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n"))).collect();
        asks.into_iter().for_each(|ask| assert!(ask.join().unwrap().ends_with("done")));
    };
    all(4);
    assert!(start.elapsed() < Duration::from_millis(1200), "{:?}", start.elapsed());
    let start = Instant::now();
    all(8);
    assert!(start.elapsed() >= Duration::from_millis(800), "{:?}", start.elapsed());
    #[cfg(target_os = "linux")]
    assert_eq!(listens(port), ["00000000"]);
}

// @spec OUT-008, OUT-011, OUT-012
#[test]
fn says_why_it_cannot_serve_and_stops_when_told() {
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free_port();
    let folder = built(&format!(
        r#"{SITE}fn tried(t: system.Terminal, do: fn() fails NetworkError) {{
  match do() {{ NetworkError as problem => t.print(problem.message) }}
}}
fn short(t: system.Terminal, net: system.Network, clock: system.Clock) {{
  match clock.within(limit: 200.milliseconds, do: fn() {{ try net.serve(port: {port}, answer) }}) {{
    TooSlow => t.print("stopped")
    NetworkError as problem => t.print(problem.message)
  }}
}}
fn main(t: system.Terminal, net: system.Network, clock: system.Clock) {{
  tried(t, do: fn() {{ try net.serve(port: {taken}, answer) }})
  tried(t, do: fn() {{ try net.serve(port: 70000, answer) }})
  tried(t, do: fn() {{ try net.only("a.example").serve(port: {port}, answer) }})
  short(t, net, clock)
  short(t, net, clock)
}}
"#,
        taken = taken.local_addr().unwrap().port()
    ));
    let at = taken.local_addr().unwrap().port();
    assert_eq!(
        said(&folder),
        format!("port {at} could not be used: another program listens there.\nport 70000 could not be used: a port is a number from 1 to 65535.\nport {port} could not be used: only a.example may be reached here.\nstopped\nstopped\n")
    );
}

// @spec OUT-010
#[test]
fn answers_are_plain_data_in_tests() {
    passes(&format!(
        "{SITE}test answer(Request.to(\"/hello/you\")) == Answer.text(\"Hello, you!\")
test answer(Request.to(\"https://a.example/hello/you?x=1\")).body == \"Hello, you!\".bytes
test answer(Request.to(\"/x\")).status == 404
test Request.to(\"https://a.example\").path == \"/\"
test Request.to(\"/a%2\").path == \"/a%2\" and Request.to(\"/%ff\").path == \"/%ff\"
test Request.to(\"/?a=1&b&a=2\").query == [\"a\": \"2\", \"b\": \"\"]
"
    ));
}

// ---- Mock ----

// @spec OUT-060, STR-070, STR-071
#[test]
fn mocks_the_network() {
    passes(
        r#"const a = "https://a.example/x"
fn lines(net: system.Network) -> List<Text> fails NetworkError {
  var made: List<Text> = []
  try with line = net.connect("wss://a.example/x") {
    try line.send("hi")
    for message in try line.messages() { made = made.add(message) }
  }
  made
}
fn saved(net: system.Network, files: system.Files) -> Text fails NetworkError, FileError, NoSuchFile {
  try with file = files.create("a") { try net.download(address: a, into: file) }
  try files.read_text("a")
}
test system.Network.mock([a: "hello"]).get(a) == "hello"
test system.Network.mock([a: "hello"]).get("https://b.example") fails NetworkError(address: "https://b.example", status: None, why: "nothing answers there")
test system.Network.mock([a: "hello"]).only("b.example").get(a) fails NetworkError(address: a, status: None, why: "only b.example may be reached here")
test system.Network.mock([a: "one\ntwo"]).post(address: a, body: "x") == "one\ntwo"
test lines(system.Network.mock(["wss://a.example/x": "one\ntwo"])) == ["one", "two"]
test saved(net: system.Network.mock([a: "all"]), files: system.Files.mock([:])) == "all"
fn lost(_: Request) -> Answer { Answer.text(text: "", status: 500) }
fn told(request: Request) -> Answer { Answer.text("{request.method} {request.path}") }
test system.Network.mock([:], by: lost).get(a) fails NetworkError(address: a, status: Some(500), why: "it answered 500, internal server error")
test system.Network.mock([:], by: told).post(address: a, body: "") == "POST /x"
test {
  const net = system.Network.mock([a: "hello"])
  match net.only("a.example").post(address: a, body: "b") {
    _ => {}
    NetworkError => {}
  }
  net.asked().map(fn(request) { [request.method, request.address] }) == [["POST", a]]
}
fn late(net: system.Network, clock: system.Clock) -> Text {
  match clock.within(limit: 10.seconds, do: fn() { try net.get(a) }) {
    text => text
    TooSlow => "too slow"
    NetworkError => "none"
  }
}
test late(net: system.Network.mock([:], never_answers: [a]), clock: system.Clock.mock()) == "too slow"
"#,
    );
    let stuck = problems("fn b(net: system.Network) -> Text fails NetworkError { try net.get(\"https://a.example\") }\ntest b(system.Network.mock([:], never_answers: [\"https://a.example\"])) == \"\"");
    assert!(stuck.contains("waiting at try.lid:3:60: net.get(\"https://a.example\")"), "{stuck}");
}
