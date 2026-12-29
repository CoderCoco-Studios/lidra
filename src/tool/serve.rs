//! Gives out the folder of a page from this machine, for `lidra run --on web`.

use crate::say;
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

/// Every file of the page, by its address.
pub type Page = BTreeMap<String, Vec<u8>>;

fn read(folder: &Path, under: &str, page: &mut Page) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = format!("{under}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read(&entry.path(), &format!("{name}/"), page)?;
        } else {
            page.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

/// The page in this folder, read whole so that the folder can go.
pub fn page(folder: &Path) -> Result<Page, String> {
    let mut page = Page::new();
    read(folder, "/", &mut page).map_err(|why| format!("Lidra could not read the page it built: {why}"))?;
    if let Some(first) = page.get("/index.html").cloned() {
        page.insert("/".into(), first);
    }
    Ok(page)
}

/// Shows the page in the person's browser, until the tool is stopped. A browser keeps the
/// page's files by its address, so a program has the same port each time if it is free.
// @spec WASM-003
pub fn show(page: Page, name: &str, program: &Path) -> Result<u8, String> {
    let whole = crate::languages::imports::packages::real_path(program).unwrap_or(program.into());
    let own = whole.to_string_lossy().bytes().fold(5381u32, |all, byte| all.wrapping_mul(33) ^ u32::from(byte));
    let ports = (0..20).map(|more| 20000 + ((own + more) % 12000) as u16).chain([0]);
    let door = ports.filter_map(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok()).next().ok_or("Lidra cannot show this page, because no port of this machine is free.")?;
    let address = format!("http://{}/", door.local_addr().map_err(|why| format!("Lidra cannot show this page: {why}"))?);
    say(&format!("Showing {name} at {address}"));
    open(&address);
    let page = Arc::new(page);
    for line in door.incoming().flatten() {
        let page = Arc::clone(&page);
        std::thread::spawn(move || answer(line, &page));
    }
    Ok(0)
}

/// Asks the system to open an address. Where it cannot, the person has read it. Windows is
/// not asked where the person names a browser of their own, as `xdg-open` heeds it elsewhere.
// @spec SYS-023
fn open(address: &str) {
    let own = std::env::var("BROWSER").ok().filter(|own| cfg!(windows) && !own.is_empty());
    let program = if let Some(own) = &own {
        own
    } else if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = Command::new(program).arg(address).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase().as_str() {
        "js" => "text/javascript",
        "css" => "text/css",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff2" => "font/woff2",
        "vtt" => "text/vtt",
        _ => "text/html; charset=utf-8",
    }
}

/// The bytes that a browser asks for of a film or sound: `bytes=2-5`, `bytes=2-` or `bytes=-3`.
fn range(asks: &str, size: usize) -> Option<(usize, usize)> {
    let (from, to) = asks.trim().strip_prefix("bytes=")?.split_once('-')?;
    let (from, to) = match (from.parse::<usize>(), to.parse::<usize>()) {
        (Ok(from), Ok(to)) => (from, to.saturating_add(1).min(size)),
        (Ok(from), Err(_)) if to.is_empty() => (from, size),
        (Err(_), Ok(last)) if from.is_empty() => (size.saturating_sub(last), size),
        _ => return None,
    };
    (from < to).then_some((from, to))
}

fn answer(line: TcpStream, page: &Page) -> Option<()> {
    line.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    let mut reads = BufReader::new(&line);
    let mut next = || {
        let mut words = String::new();
        reads.read_line(&mut words).ok().filter(|size| (1..8192).contains(size)).map(|_| words.trim_end().to_string())
    };
    let first = next()?;
    let mut words = first.split(' ');
    let (method, address) = (words.next()?, words.next()?);
    let mut wanted = None;
    while let Some(header) = next().filter(|header| !header.is_empty()) {
        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("range") {
                wanted = Some(value.to_string());
            }
        }
    }
    let name = address.split(['?', '#']).next()?;
    let mut says = &line;
    let Some(file) = page.get(name).filter(|_| method == "GET" || method == "HEAD") else {
        says.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").ok()?;
        return None;
    };
    let part = wanted.and_then(|wanted| range(&wanted, file.len()));
    let (from, to) = part.unwrap_or((0, file.len()));
    let status = if part.is_some() { format!("206 Partial Content\r\ncontent-range: bytes {from}-{}/{}", to - 1, file.len()) } else { "200 OK".to_string() };
    let head = format!("HTTP/1.1 {status}\r\ncontent-type: {}\r\ncontent-length: {}\r\naccept-ranges: bytes\r\ncache-control: no-store\r\nconnection: close\r\n\r\n", kind(if name == "/" { "" } else { name }), to - from);
    says.write_all(head.as_bytes()).ok()?;
    if method == "GET" {
        says.write_all(&file[from..to]).ok()?;
    }
    Some(())
}
