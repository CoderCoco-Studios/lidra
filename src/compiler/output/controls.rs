//! Microsoft's controls, WinUI 3, for an app on a native window on Windows. They are no part
//! of Windows, so a program brings their files along: docs/intent/native.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::shared::fingerprint::sha256;
use crate::shared::names::filled;

/// The parts of Microsoft's Windows App SDK that a screen needs, and their fingerprints.
// @spec NATIVE-047
const VERSION: &str = "2.7.2";
const PACKAGES: [(&str, &str); 3] = [
    ("foundation", "a9adc6a1b868aa3ff4b726a27998f2c6d40de025ca3aa5f695d7d93b04062b38"),
    ("interactiveexperiences", "0c13e1aa123401481ae230b313d40304084002256013925aee96c89f372744b5"),
    ("winui", "59eda5a550a80c0613d4ad8529b51241fbbbcec20da8a029fd9931e71f2b6435"),
];
/// What the manifest begins with: the Windows it knows, and that it draws each screen's dots
/// itself.
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly manifestVersion="1.0" xmlns="urn:schemas-microsoft-com:asm.v1">
<assemblyIdentity type="win32" name="lidra.app" version="1.0.0.0"/>
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/><maxversiontested Id="10.0.26100.0"/></application></compatibility>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness></windowsSettings></application>
"#;

fn cannot(place: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("Lidra could not write {}: {why}", place.display())
}

/// Microsoft's files, ready to stand beside a program, and what is linked into it so that it
/// finds them.
pub struct Controls {
    files: PathBuf,
    pub linked: PathBuf,
}

/// Fetches Microsoft's files, unless this machine has them.
// @spec NATIVE-047
pub fn controls() -> Result<Controls, String> {
    let home = crate::shared::names::cache().join("windows").join(format!("winui-{VERSION}-{}", std::env::consts::ARCH));
    let made: Result<(), String> = filled(&home, |half| {
        eprintln!("Fetching Microsoft's controls, about 60 MB, which happens once");
        let files = half.join("files");
        let mut classes = String::new();
        fs::create_dir_all(&files).map_err(cannot(&files))?;
        for (name, print) in PACKAGES {
            let part = half.join(name);
            fetch(name, print, &part)?;
            let system = if cfg!(target_arch = "aarch64") { "win-arm64" } else { "win-x64" };
            keep(&part.join("runtimes-framework").join(system).join("native"), &files)?;
            fs::copy(part.join("license.txt"), files.join(format!("license of {name}.txt"))).map_err(cannot(&files))?;
            classes += &fs::read_to_string(part.join("build/native/LiftedWinRTClassRegistrations.xml")).unwrap_or_default();
            fs::remove_dir_all(&part).map_err(cannot(&part))?;
        }
        // The controls look up their own looks under this name beside the program.
        fs::copy(files.join("Microsoft.UI.Xaml.Controls.pri"), files.join("resources.pri")).map_err(cannot(&files))?;
        let manifest = half.join("app.res");
        fs::write(&manifest, resource(&manifest_of(&classes))).map_err(cannot(&manifest))?;
        Ok(Ok(()))
    })?;
    made?;
    Ok(Controls { files: home.join("files"), linked: home.join("app.res") })
}

/// Windows finds what a program uses of Microsoft's files by a list inside the program.
fn manifest_of(classes: &str) -> String {
    let mut manifest = MANIFEST.to_string();
    for library in classes.split("<InProcessServer>").skip(1) {
        let Some(name) = library.split_once("<Path>").and_then(|(_, rest)| rest.split_once("</Path>")).map(|(name, _)| name.trim()) else { continue };
        // The browser's part is not brought along.
        if name.contains("WebView2") {
            continue;
        }
        let _ = writeln!(manifest, "<file name=\"{name}\">");
        for class in library.split("ActivatableClassId=\"").skip(1).filter_map(|rest| rest.split_once('"')).map(|(class, _)| class) {
            let _ = writeln!(manifest, "<activatableClass name=\"{class}\" threadingModel=\"both\" xmlns=\"urn:schemas-microsoft-com:winrt.v1\"/>");
        }
        manifest += "</file>\n";
    }
    manifest + "</assembly>\n"
}

/// The manifest as a file of resources, which the linker puts into a program.
// @spec LLVM-001
fn resource(manifest: &str) -> Vec<u8> {
    // Each has the length of what it holds and of this head, what it is and its number, both
    // marked as numbers, and then its version, flags, language, version and notes.
    let head = |holds: usize, kind: u16, number: u16, flags: u16| {
        let mut head = [holds as u32, 32].map(u32::to_le_bytes).concat();
        head.extend([0xFFFF, kind, 0xFFFF, number, 0, 0, flags, 0, 0, 0, 0, 0].map(u16::to_le_bytes).concat());
        head
    };
    // An empty one begins the file. A manifest is of kind 24, and a program's own has the number 1.
    let mut made = [head(0, 0, 0, 0), head(manifest.len(), 24, 1, 0x30), manifest.into()].concat();
    made.resize(made.len().next_multiple_of(4), 0);
    made
}

/// Fetches one package, and unpacks it. One that is not as Lidra knows it is not used.
fn fetch(name: &str, print: &str, to: &Path) -> Result<(), String> {
    let packed = to.with_extension("zip");
    let whole = format!("microsoft.windowsappsdk.{name}");
    let from = format!("https://api.nuget.org/v3-flatcontainer/{whole}/{VERSION}/{whole}.{VERSION}.nupkg");
    let got = Command::new("curl").args(["-fsSL", "--proto", "=https", "--max-time", "600", "--retry", "3", "-o"]).arg(&packed).arg(&from).output().map_err(|_| "Fetching Microsoft's controls needs curl, and it is not installed.\n  try: install curl")?;
    if !got.status.success() {
        return Err(format!("Lidra could not fetch {whole}, a part of Microsoft's controls: {}", String::from_utf8_lossy(&got.stderr).trim().trim_start_matches("curl: ")));
    }
    if sha256(&fs::read(&packed).map_err(cannot(&packed))?) != print {
        return Err(format!("{whole} {VERSION} from {from} is not the file that Lidra knows, so it is not used."));
    }
    fs::create_dir_all(to).map_err(cannot(to))?;
    // Windows has a tar of its own that reads these. Another may stand before it on the PATH.
    let tar = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("bsdtar"), |system| Path::new(&system).join("System32").join("tar.exe"));
    let done = Command::new(tar).arg("-xf").arg(&packed).arg("-C").arg(to).args(["license.txt", "runtimes-framework", "build"].iter().filter(|part| name == "winui" || **part != "build")).output();
    match done {
        Ok(done) if done.status.success() => fs::remove_file(&packed).map_err(cannot(&packed)),
        Ok(done) => Err(format!("Lidra could not unpack {whole}: {}", String::from_utf8_lossy(&done.stderr).trim())),
        Err(why) => Err(format!("Lidra could not unpack {whole}: {why}")),
    }
}

/// Takes along what a program needs: no programs of their own, and nothing for phones.
fn keep(from: &Path, to: &Path) -> Result<(), String> {
    for entry in fs::read_dir(from).map_err(cannot(from))? {
        let entry = entry.map_err(cannot(from))?.path();
        let name = entry.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let there = to.join(&name);
        if entry.is_dir() {
            fs::create_dir_all(&there).map_err(cannot(&there))?;
            keep(&entry, &there)?;
        } else if entry.extension() != Some(OsStr::new("exe")) && !name.ends_with(".Phone.dll.mui") {
            fs::rename(&entry, &there).map_err(cannot(&there))?;
        }
    }
    Ok(())
}

impl Controls {
    /// Puts the files in a program's folder, leaving those that are there. A folder that
    /// goes away again is lent them instead, which takes no time.
    // @spec NATIVE-046
    pub fn beside(&self, folder: &Path, lent: bool) -> Result<(), String> {
        fs::create_dir_all(folder).map_err(cannot(folder))?;
        put(&self.files, folder, lent)
    }
}

fn put(from: &Path, to: &Path, lent: bool) -> Result<(), String> {
    for entry in fs::read_dir(from).map_err(cannot(from))? {
        let entry = entry.map_err(cannot(from))?.path();
        let there = to.join(entry.file_name().unwrap_or_default());
        if entry.is_dir() {
            fs::create_dir_all(&there).map_err(cannot(&there))?;
            put(&entry, &there, lent)?;
        } else if fs::metadata(&there).ok().map(|had| had.len()) != fs::metadata(&entry).ok().map(|has| has.len()) && !(lent && fs::hard_link(&entry, &there).is_ok()) {
            fs::copy(&entry, &there).map_err(cannot(&there))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_names_each_class_under_its_library() {
        let classes = "<InProcessServer><Path>A.dll</Path><ActivatableClass ActivatableClassId=\"A.One\" ThreadingModel=\"both\" /></InProcessServer><InProcessServer><Path>Microsoft.Web.WebView2.Core.dll</Path><ActivatableClass ActivatableClassId=\"B\" /></InProcessServer>";
        let made = manifest_of(classes);
        assert!(made.ends_with("<file name=\"A.dll\">\n<activatableClass name=\"A.One\" threadingModel=\"both\" xmlns=\"urn:schemas-microsoft-com:winrt.v1\"/>\n</file>\n</assembly>\n"), "{made}");
    }

    // @spec LLVM-001
    #[test]
    fn a_list_is_a_file_of_resources_without_another_tool() {
        let made = resource("<list>");
        let begins = [0, 0, 0, 0, 32, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0];
        assert_eq!((&made[..16], &made[16..32]), (&begins[..], &[0; 16][..]));
        assert_eq!(made[32..56], [6, 0, 0, 0, 32, 0, 0, 0, 0xFF, 0xFF, 24, 0, 0xFF, 0xFF, 1, 0, 0, 0, 0, 0, 0x30, 0, 0, 0]);
        assert_eq!(&made[56..], b"\0\0\0\0\0\0\0\0<list>\0\0");
    }
}
