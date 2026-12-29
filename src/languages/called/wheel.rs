//! A wheel, the file in which Python's packages come: a zip whose files are not compressed.

use crate::shared::fingerprint::sha256;

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |sum, byte| (0..8).fold(sum ^ u32::from(*byte), |sum, _| if sum & 1 == 1 { sum >> 1 ^ 0xedb8_8320 } else { sum >> 1 }))
}

/// Base64 in the letters that names can have, without its `=`.
fn letters(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut made = String::new();
    for three in bytes.chunks(3) {
        let all = three.iter().fold(0u32, |all, byte| all << 8 | u32::from(*byte)) << (8 * (3 - three.len()));
        made.extend((0..=three.len()).map(|at| LETTERS[(all >> (18 - 6 * at) & 63) as usize] as char));
    }
    made
}

/// The bytes of a zip with these files. The same files always give the same bytes.
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut made, mut list) = (Vec::new(), Vec::new());
    for (name, bytes) in files {
        let at = made.len() as u32;
        // Names in UTF-8, no compression, and the first day that a zip can have.
        let mut head: Vec<u8> = [20u16, 0x800, 0, 0, 0x21].iter().flat_map(|part| part.to_le_bytes()).collect();
        head.extend([crc32(bytes), bytes.len() as u32, bytes.len() as u32].iter().flat_map(|part| part.to_le_bytes()));
        head.extend((name.len() as u16).to_le_bytes());
        head.extend(0u16.to_le_bytes());
        made.extend(b"PK\x03\x04");
        made.extend(&head);
        made.extend(name.as_bytes());
        made.extend(bytes);
        list.extend(b"PK\x01\x02\x14\x03");
        list.extend(&head);
        list.extend([0u8; 6]);
        list.extend((0o100_644u32 << 16).to_le_bytes());
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (at, count) = (made.len() as u32, files.len() as u16);
    made.extend(&list);
    made.extend(b"PK\x05\x06\0\0\0\0");
    made.extend([count, count].iter().flat_map(|part| part.to_le_bytes()));
    made.extend([list.len() as u32, at].iter().flat_map(|part| part.to_le_bytes()));
    made.extend([0, 0]);
    made
}

/// A version as Python writes it, which has names of its own for what comes before a release.
// @spec CALLED-007
pub fn version(version: &str) -> Option<String> {
    let (version, build) = version.split_once('+').map_or((version, None), |(version, build)| (version, Some(build)));
    let (numbers, before) = version.split_once('-').map_or((version, None), |(numbers, before)| (numbers, Some(before)));
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !numbers.split('.').all(is_number) {
        return None;
    }
    let mut made = numbers.to_string();
    if let Some(before) = before {
        let (word, count) = before.split_at(before.find(['.', '-']).unwrap_or(before.trim_end_matches(|letter: char| letter.is_ascii_digit()).len()));
        let count = count.trim_start_matches(['.', '-']);
        let short = match word { "alpha" | "a" => "a", "beta" | "b" => "b", "rc" | "pre" | "preview" => "rc", "dev" => ".dev", _ => return None };
        if !count.is_empty() && !is_number(count) {
            return None;
        }
        made += &format!("{short}{}", if count.is_empty() { "0" } else { count });
    }
    if let Some(build) = build {
        if !build.split(['.', '-']).all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric())) {
            return None;
        }
        made += &format!("+{}", build.replace('-', ".").to_lowercase());
    }
    Some(made)
}

/// The systems that a native library runs on, as Python names them. On Linux that goes by
/// the newest part of the C library that it uses.
pub fn system(library: &[u8]) -> String {
    let processor = if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") { "arm64" } else { std::env::consts::ARCH };
    if cfg!(target_os = "macos") {
        return format!("macosx_11_0_{processor}");
    }
    if cfg!(windows) {
        return format!("win_{}", if processor == "x86_64" { "amd64" } else { "arm64" });
    }
    let mark = b"GLIBC_2.";
    let newest = library.windows(mark.len()).enumerate().filter(|(_, part)| part == mark).filter_map(|(at, _)| {
        let digits: String = library[at + mark.len()..].iter().take_while(|byte| byte.is_ascii_digit()).map(|byte| *byte as char).collect();
        digits.parse::<u32>().ok()
    });
    newest.max().map_or(format!("linux_{processor}"), |newest| format!("manylinux_2_{}_{processor}", newest.max(17)))
}

/// Whether a wheel is for the same kind of machine as another of this system's.
pub fn is_for(wheel: &str, system: &str) -> bool {
    let kind = |system: &str| (["linux", "macosx", "win"].into_iter().find(|kind| system.contains(kind)), ["x86_64", "amd64", "aarch64", "arm64"].into_iter().find(|processor| system.ends_with(processor)));
    wheel.strip_suffix(".whl").and_then(|name| name.rsplit_once('-')).is_some_and(|(_, other)| kind(other) == kind(system))
}

pub struct About<'a> {
    pub name: &'a str,
    pub version: &'a str,
    pub summary: &'a str,
    pub read_me: &'a str,
    pub system: &'a str,
}

/// The wheel's name, and its bytes.
pub fn wheel(about: &About, mut files: Vec<(String, Vec<u8>)>) -> (String, Vec<u8>) {
    let About { name, version, summary, read_me, system } = about;
    let start = format!("{}-{version}", name.replace(['-', '.'], "_"));
    let info = format!("{start}.dist-info");
    let metadata = format!("Metadata-Version: 2.1\nName: {name}\nVersion: {version}\nSummary: {}\nRequires-Python: >=3.10\nDescription-Content-Type: text/markdown\n\n{read_me}", summary.replace('\n', " "));
    files.push((format!("{info}/METADATA"), metadata.into()));
    files.push((format!("{info}/WHEEL"), format!("Wheel-Version: 1.0\nGenerator: lidra\nRoot-Is-Purelib: false\nTag: py3-none-{system}\n").into()));
    let record = files.iter().map(|(name, bytes)| {
        let sum = sha256(bytes);
        let sum: Vec<u8> = (0..32).filter_map(|at| u8::from_str_radix(&sum[at * 2..at * 2 + 2], 16).ok()).collect();
        format!("{name},sha256={},{}\n", letters(&sum), bytes.len())
    });
    let record = record.collect::<String>() + &format!("{info}/RECORD,,\n");
    files.push((format!("{info}/RECORD"), record.into()));
    (format!("{start}-py3-none-{system}.whl"), zip(&files))
}
