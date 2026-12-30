//! Makes an app for Android from a program, and puts it on a phone. It uses Android's own
//! tools and no build system: docs/intent/phones/phones-design.md

use crate::compiler::output::build::Workshop;
use crate::compiler::output::Program;
use crate::languages::imports::packages::App;
use crate::shared::fingerprint::{fingerprint, sha256};
use crate::shared::names::filled;
use crate::languages::java;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;

const JAVA: &str = include_str!("../../library/native/screens/android/Lidra.java");
const MANIFEST: &str = include_str!("../../library/native/screens/android/AndroidManifest.xml");
/// Google's Material library and all it stands on: each with its version and the print of
/// its file.
const LIBRARIES: &str = include_str!("../../library/native/screens/android/libraries.txt");
const LOOKS: [(&str, &str); 4] = [
    ("values/look.xml", include_str!("../../library/native/screens/android/res/values/look.xml")),
    ("drawable/lidra_back.xml", include_str!("../../library/native/screens/android/res/drawable/lidra_back.xml")),
    ("drawable/lidra_close.xml", include_str!("../../library/native/screens/android/res/drawable/lidra_close.xml")),
    ("drawable/lidra_icon.xml", include_str!("../../library/native/screens/android/res/drawable/lidra_icon.xml")),
];
/// Android 10, the oldest that an app runs on.
const OLDEST: &str = "29";
/// Another number here has every machine make that part anew, where the steps change.
const STEPS: &str = "1";
/// What keeps the shrinker from what C and Android itself call by name.
const KEPT: &str = "-dontobfuscate
-dontwarn **
-keep class lidra.** { *; }
-keepclassmembers class * implements android.os.Parcelable { public static final ** CREATOR; }
-keepclassmembers enum * { public static **[] values(); public static ** valueOf(java.lang.String); }
-keepattributes *Annotation*
";
/// Android's own headers, and what stands in for `exit`, for `main` and for a call that Android 10 does not have.
const INSTEAD: [&str; 10] = ["-D_GNU_SOURCE", "-include", "jni.h", "-include", "android/log.h", "-include", "android/looper.h", "-Dmain=lidra_main", "-Dexit=lidra_ends", "-Dpthread_cond_clockwait(c,m,k,t)=pthread_cond_timedwait_monotonic_np(c,m,t)"];

/// Android's build tools on this machine.
pub struct Kit {
    home: PathBuf,
    tools: PathBuf,
    platform: PathBuf,
    clang: PathBuf,
}

fn cannot(place: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("Lidra could not write {}: {why}", place.display())
}

/// The folder with the highest version in its name.
fn newest(of: &Path) -> Option<PathBuf> {
    let number = |path: &PathBuf| -> Vec<u32> { path.file_name().unwrap_or_default().to_string_lossy().split(|letter: char| !letter.is_ascii_digit()).filter_map(|part| part.parse().ok()).collect() };
    fs::read_dir(of).ok()?.filter_map(|entry| Some(entry.ok()?.path())).filter(|path| path.is_dir()).max_by_key(number)
}

fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

impl Kit {
    /// Finds the tools, or says which are missing and how to get them.
    // @spec PHONE-006
    pub fn find() -> Result<Kit, String> {
        let under = |name: &str, rest: &str| std::env::var_os(name).map(|home| PathBuf::from(home).join(rest));
        let named = under("ANDROID_HOME", "").or_else(|| under("ANDROID_SDK_ROOT", ""));
        let usual = [under("HOME", "Android/Sdk"), under("HOME", "Library/Android/sdk"), under("LOCALAPPDATA", "Android/Sdk")];
        let home = named.or_else(|| usual.into_iter().flatten().find(|home| home.is_dir()));
        let Some(home) = home.filter(|home| home.is_dir()) else {
            return Err("What builds an app for Android is not on this machine.\n  try: install Android Studio from developer.android.com/studio, or set ANDROID_HOME to the folder of an Android SDK".into());
        };
        let missing = |what: &str, part: &str| format!("The Android SDK in {} has no {what}.\n  try: sdkmanager \"{part}\", or Android Studio's SDK Manager", home.display());
        let tools = newest(&home.join("build-tools")).ok_or_else(|| missing("build tools", "build-tools;36.0.0"))?;
        let platform = newest(&home.join("platforms")).map(|folder| folder.join("android.jar")).filter(|jar| jar.is_file()).ok_or_else(|| missing("platform", "platforms;android-36"))?;
        let ndk = std::env::var_os("ANDROID_NDK_HOME").map(PathBuf::from).or_else(|| newest(&home.join("ndk"))).ok_or_else(|| missing("NDK, which builds machine code", "ndk;29.0.14206865"))?;
        let clang = newest(&ndk.join("toolchains/llvm/prebuilt")).map(|host| host.join("bin").join(exe("clang"))).filter(|clang| clang.is_file()).ok_or_else(|| missing("Clang in its NDK", "ndk;29.0.14206865"))?;
        java::found()?;
        Ok(Kit { home, tools, platform, clang })
    }

    fn adb(&self) -> Command {
        Command::new(self.home.join("platform-tools").join(exe("adb")))
    }
}

/// Runs one of the tools, and gives what it prints.
fn done(command: &mut Command, what: &str) -> Result<String, String> {
    let done = command.output().map_err(|why| format!("Lidra could not start {what}: {why}"))?;
    if done.status.success() {
        return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
    }
    let says = [&done.stderr, &done.stdout].map(|said| String::from_utf8_lossy(said).lines().filter(|line| !line.starts_with("Picked up ")).collect::<Vec<_>>().join("\n")).join("\n");
    Err(format!("{what} could not do its part. That is a fault in Lidra or its setup, not in your file.\n{}", says.trim()))
}

fn jdk(name: &str) -> Result<Command, String> {
    let file = java::found()?.home.join("bin").join(exe(name));
    if !file.is_file() {
        return Err(format!("Lidra needs a whole JDK to build an app for Android, and {} is not there.\n  try: install a JDK from adoptium.net", file.display()));
    }
    Ok(Command::new(file))
}

/// Files with one of these endings, in this folder and those inside it.
fn files(folder: &Path, ending: &str, found: &mut Vec<PathBuf>) {
    let mut all: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().filter_map(|entry| Some(entry.ok()?.path())).collect();
    all.sort();
    for path in all {
        if path.is_dir() {
            files(&path, ending, found);
        } else if path.to_string_lossy().ends_with(ending) {
            found.push(path);
        }
    }
}

fn make(folder: &Path) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(cannot(folder))
}

/// Fetches one library, unless this machine has it, and refuses one that was changed.
fn fetched(line: &str) -> Result<PathBuf, String> {
    let (name, print) = line.split_once(' ').unwrap_or_default();
    let [group, own, version, form] = name.split(':').collect::<Vec<_>>()[..] else { return Err(format!("{line} names no library")) };
    let folder = crate::shared::names::cache().join("android").join("libraries");
    let file = folder.join(format!("{own}-{version}.{form}"));
    if file.is_file() {
        return Ok(file);
    }
    make(&folder)?;
    let half = folder.join(format!("half-{}-{own}", std::process::id()));
    let path = format!("{}/{own}/{version}/{own}-{version}.{form}", group.replace('.', "/"));
    let mut said = String::new();
    for from in ["https://dl.google.com/dl/android/maven2", "https://repo1.maven.org/maven2"] {
        let got = Command::new("curl").args(["-fsSL", "--proto", "=https", "--max-time", "600", "--retry", "3", "-o"]).arg(&half).arg(format!("{from}/{path}")).output().map_err(|_| "Fetching Android's libraries needs curl, and it is not installed.\n  try: install curl")?;
        if got.status.success() {
            let bytes = fs::read(&half).map_err(cannot(&half))?;
            if sha256(&bytes) != print {
                let _ = fs::remove_file(&half);
                return Err(format!("{own} {version} from {from} is not the file that Lidra knows, so it is not used."));
            }
            fs::rename(&half, &file).map_err(cannot(&file))?;
            return Ok(file);
        }
        // One of the two always says that it has no such file.
        let why = String::from_utf8_lossy(&got.stderr).trim().trim_start_matches("curl: ").to_string();
        said = if said.is_empty() || !why.contains("404") { why } else { said };
    }
    let _ = fs::remove_file(&half);
    Err(format!("Lidra could not fetch {own}, a part of Google's Material library: {said}"))
}

/// The part of an app that is the same for every program, made once: the phone's controls
/// and what they look like.
fn base(kit: &Kit) -> Result<PathBuf, String> {
    let looks: String = LOOKS.iter().map(|(name, what)| format!("{name}{what}")).collect();
    let print = fingerprint(&[JAVA, LIBRARIES, KEPT, &looks, STEPS, &kit.tools.to_string_lossy(), &kit.platform.to_string_lossy()].join("\0"));
    let home = crate::shared::names::cache().join("android").join(format!("base-{}", &print[..24]));
    filled(&home, |half| {
        eprintln!("Preparing Android's controls, which takes a few minutes the first time");
        let lines: Vec<&str> = LIBRARIES.lines().collect();
        let mut libraries = Vec::new();
        for some in lines.chunks(8) {
            let got: Vec<_> = std::thread::scope(|scope| some.iter().map(|line| scope.spawn(move || fetched(line))).collect::<Vec<_>>().into_iter().map(|one| one.join().expect("fetching does not panic")).collect());
            libraries.extend(got.into_iter().collect::<Result<Vec<PathBuf>, _>>()?);
        }
        let work = half.join("work");
        let (looks, classes) = (half.join("looks"), work.join("classes"));
        for folder in [&looks, &classes, &half.join("dex"), &work.join("own")] {
            make(folder)?;
        }
        let (mut jars, mut names, mut rules) = (Vec::new(), Vec::new(), vec![work.join("kept.txt")]);
        fs::write(&rules[0], KEPT).map_err(cannot(&rules[0]))?;
        let aapt = || Command::new(kit.tools.join(exe("aapt2")));
        for library in &libraries {
            if library.extension().is_some_and(|end| end == "jar") {
                jars.push(library.clone());
                continue;
            }
            let name = library.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let inside = work.join(&name);
            make(&inside)?;
            done(jdk("jar")?.arg("xf").arg(library).current_dir(&inside), "jar")?;
            jars.extend(Some(inside.join("classes.jar")).filter(|jar| jar.is_file()));
            rules.extend(Some(inside.join("proguard.txt")).filter(|file| file.is_file()));
            if fs::read_dir(inside.join("res")).is_ok_and(|mut all| all.next().is_some()) {
                done(aapt().args(["compile", "--dir"]).arg(inside.join("res")).arg("-o").arg(looks.join(format!("{name}.zip"))), "aapt2")?;
            }
            let about = fs::read_to_string(inside.join("AndroidManifest.xml")).unwrap_or_default();
            if fs::metadata(inside.join("R.txt")).is_ok_and(|about| about.len() > 0) {
                names.extend(about.split("package=\"").nth(1).and_then(|rest| rest.split('"').next()).map(String::from));
            }
        }
        for (name, what) in LOOKS {
            let file = work.join("res").join(name);
            make(file.parent().unwrap_or(&work))?;
            fs::write(&file, what).map_err(cannot(&file))?;
        }
        done(aapt().args(["compile", "--dir"]).arg(work.join("res")).arg("-o").arg(looks.join("own.zip")), "aapt2")?;
        names.sort();
        names.dedup();
        let manifest = work.join("AndroidManifest.xml");
        fs::write(&manifest, manifest_of(&App { identity: "lidra.app".into(), version: "1.0.0".into(), ..App::default() }, false, false)).map_err(cannot(&manifest))?;
        let own = work.join("own");
        let mut link = aapt();
        link.args(["link", "--auto-add-overlay", "--custom-package", "lidra", "-I"]).arg(&kit.platform).arg("--manifest").arg(&manifest).arg("--java").arg(&own).arg("--proguard").arg(work.join("made.txt")).args(["--extra-packages", &names.join(":"), "-o"]).arg(work.join("none.apk"));
        done(link.args(compiled(&looks)?), "aapt2")?;
        rules.push(work.join("made.txt"));
        fs::write(own.join("Lidra.java"), JAVA).and_then(|()| fs::rename(own.join("Lidra.java"), own.join("Main.java"))).map_err(cannot(&own))?;
        let mut sources = Vec::new();
        files(&own, ".java", &mut sources);
        let path = std::env::join_paths(std::iter::once(&kit.platform).chain(&jars)).map_err(|why| why.to_string())?;
        done(jdk("javac")?.args(["-nowarn", "-encoding", "UTF-8", "-source", "17", "-target", "17", "-cp"]).arg(&path).arg("-d").arg(&classes).args(&sources), "javac")?;
        done(jdk("jar")?.arg("cf").arg(work.join("own.jar")).arg("-C").arg(&classes).arg("."), "jar")?;
        let mut shrink = jdk("java")?;
        shrink.arg("-cp").arg(kit.tools.join("lib").join("d8.jar")).args(["com.android.tools.r8.R8", "--release", "--min-api", OLDEST, "--lib"]).arg(&kit.platform).arg("--output").arg(half.join("dex"));
        for rule in &rules {
            shrink.arg("--pg-conf").arg(rule);
        }
        done(shrink.arg(work.join("own.jar")).args(&jars), "Android's R8")?;
        let _ = fs::remove_dir_all(&work);
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");
    Ok(home)
}

/// Each file of looks, as `aapt2` takes it, with Lidra's own last.
fn compiled(looks: &Path) -> Result<Vec<PathBuf>, String> {
    let mut all = Vec::new();
    files(looks, ".zip", &mut all);
    all.sort_by_key(|file| file.ends_with("own.zip"));
    Ok(all.into_iter().flat_map(|file| [PathBuf::from("-R"), file]).collect())
}

fn escaped(words: &str) -> String {
    words.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

/// A version as the one number that Android compares.
fn number(version: &str) -> u64 {
    let parts: Vec<u64> = version.split(['.', '-', '+']).map_while(|part| part.parse().ok()).chain([0, 0, 0]).take(3).collect();
    (parts[0] * 1_000_000 + parts[1].min(999) * 1000 + parts[2].min(999)).max(1)
}

// @spec PHONE-013
fn manifest_of(app: &App, reaches: bool, icon: bool) -> String {
    let permission = if reaches { "\n<uses-permission android:name=\"android.permission.INTERNET\"/>" } else { "" };
    MANIFEST
        .replace("IDENTITY", &app.identity)
        .replace("NUMBER", &number(&app.version).to_string())
        .replace("VERSION", &escaped(&app.version))
        .replace("OWN", app.identity.rsplit('.').next().unwrap_or(&app.identity))
        .replace("PERMISSIONS", permission)
        .replace("ICON", if icon { "@mipmap/icon" } else { "@drawable/lidra_icon" })
        // A name may not start as one of Android's own.
        .replace("NAME", &escaped(&app.name).replace('\\', "\\\\").replace('\'', "\\'").replace('@', "\\@"))
}

/// The author's own key, made the first time. Android takes a new version of an app only
/// with the key of the one before.
fn key() -> Result<(PathBuf, bool), String> {
    let home = |rest: &str| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(rest));
    let folder = if cfg!(target_os = "macos") {
        home("Library/Application Support/lidra")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(|home| PathBuf::from(home).join("lidra"))
    } else {
        std::env::var_os("XDG_DATA_HOME").map(|home| PathBuf::from(home).join("lidra")).or_else(|| home(".local/share/lidra"))
    };
    let file = std::env::var_os("LIDRA_ANDROID_KEY").map(PathBuf::from).or_else(|| Some(folder?.join("android.jks"))).ok_or("Lidra found no folder of yours to keep a key in. Set LIDRA_ANDROID_KEY to a file for it.")?;
    if file.is_file() {
        return Ok((file, false));
    }
    make(file.parent().unwrap_or(Path::new(".")))?;
    done(jdk("keytool")?.args(["-genkeypair", "-keystore"]).arg(&file).args(["-storepass", PASS, "-keypass", PASS, "-alias", NAMED, "-keyalg", "RSA", "-keysize", "2048", "-validity", "10950", "-dname", "CN=Lidra app"]), "keytool")?;
    #[cfg(unix)]
    fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600)).map_err(cannot(&file))?;
    Ok((file, true))
}

/// The key's file is what is kept safe, as with Android's own keys for trying.
const PASS: &str = "android";
/// The name that a key goes by in its file.
const NAMED: &str = "lidra";

/// The machines that Android phones have, and the emulator of a computer.
const MACHINES: [(&str, &str, u8); 2] = [("arm64-v8a", "aarch64-linux-android", 3), ("x86_64", "x86_64-linux-android", 5)];

/// Builds the program as machine code, for one kind of phone or for all.
fn code_for(kit: &Kit, workshop: &Workshop, code: &Program, only: Option<&str>) -> Result<PathBuf, String> {
    let whole = workshop.0.join("phone");
    let build = |(machine, target, _): &(&str, &str, u8)| {
        let folder = whole.join("lib").join(machine);
        make(&folder)?;
        let with = || {
            let mut clang = Command::new(&kit.clang);
            clang.arg(format!("--target={target}{OLDEST}")).args(["-std=c11", super::build::SIGNED, "-O2", "-w", "-fPIC", "-ffp-contract=off", "-fno-math-errno", "-fvisibility=hidden"]).args(INSTEAD);
            clang
        };
        let source = code.source(&workshop.0.join(format!("{machine}.c")), with(), &|mut command| done(&mut command, "Android's Clang").map(|_| ()))?;
        let mut clang = with();
        clang.args(["-shared", "-Wl,-z,max-page-size=16384", "-Wl,--strip-all", "-o"]).arg(folder.join("liblidra.so")).args(&source).args(["-Wl,--gc-sections", "-llog", "-landroid", "-lm", "-ldl"]);
        done(&mut clang, "Android's Clang").map(|_| ())
    };
    let wanted: Vec<_> = MACHINES.iter().filter(|(machine, ..)| only.is_none_or(|only| only == *machine)).collect();
    if wanted.is_empty() {
        return Err(format!("This phone's processor is {}, and Lidra builds for arm64-v8a and x86_64.", only.unwrap_or_default()));
    }
    std::thread::scope(|scope| wanted.iter().map(|machine| scope.spawn(|| build(machine))).collect::<Vec<_>>().into_iter().map(|one| one.join().expect("building does not panic")).collect::<Result<Vec<()>, String>>())?;
    Ok(whole)
}

/// What an app is made of beside its code.
pub struct Whole<'a> {
    pub app: &'a App,
    /// Whether `main` asks for the network.
    pub reaches: bool,
    /// The folder that the icon's path starts from.
    pub folder: &'a Path,
}

/// Says what is wrong with the picture that an app has for its icon, if anything is.
// @spec PHONE-046
pub fn icon_fits(whole: &Whole) -> Result<(), String> {
    let Some(icon) = &whole.app.icon else { return Ok(()) };
    let from = whole.folder.join(icon);
    let held = fs::read(&from).map_err(|why| format!("Lidra could not read the app's icon, {}: {why}", from.display()))?;
    let wants = "An app's icon is a PNG picture, square and at least 1024 points wide";
    // A PNG file starts with eight bytes of its own, then the length and name of its first
    // part, and in that the width and the height.
    if !held.starts_with(b"\x89PNG\r\n\x1a\n") || held.len() < 24 {
        return Err(format!("{wants}, and {icon} is not a PNG picture."));
    }
    let side = |at: usize| held[at..at + 4].iter().fold(0, |sum, byte| sum << 8 | u32::from(*byte));
    let (wide, high) = (side(16), side(20));
    if wide != high || wide < 1024 {
        return Err(format!("{wants}, and {icon} is {wide} by {high}."));
    }
    Ok(())
}

/// Makes the file that a phone installs, signed.
// @spec PHONE-002
pub fn apk(kit: &Kit, workshop: &Workshop, code: &Program, whole: &Whole, only: Option<&str>) -> Result<Made, String> {
    let base = base(kit)?;
    let built = code_for(kit, workshop, code, only)?;
    let at = |name: &str| workshop.0.join(name);
    let mut looks = compiled(&base.join("looks"))?;
    if let Some(icon) = &whole.app.icon {
        let from = whole.folder.join(icon);
        let place = at("icon/mipmap-xxxhdpi/icon.png");
        make(place.parent().unwrap_or(&workshop.0))?;
        fs::copy(&from, &place).map_err(|why| format!("Lidra could not read the app's icon, {}: {why}", from.display()))?;
        done(Command::new(kit.tools.join(exe("aapt2"))).args(["compile", "--dir"]).arg(at("icon")).arg("-o").arg(at("icon.zip")), "aapt2")?;
        looks.extend([PathBuf::from("-R"), at("icon.zip")]);
    }
    let manifest = at("AndroidManifest.xml");
    fs::write(&manifest, manifest_of(whole.app, whole.reaches, whole.app.icon.is_some())).map_err(cannot(&manifest))?;
    let (loose, tight) = (at("loose.apk"), at("app.apk"));
    let link = |to: &Path, how: &[&str]| done(Command::new(kit.tools.join(exe("aapt2"))).args(["link", "--auto-add-overlay", "-I"]).arg(&kit.platform).arg("--manifest").arg(&manifest).args(how).arg("-o").arg(to).args(&looks), "aapt2");
    link(&loose, &[])?;
    let mut dex = Vec::new();
    files(&base.join("dex"), ".dex", &mut dex);
    let mut pack = jdk("jar")?;
    pack.arg("ufM").arg(&loose);
    for file in &dex {
        pack.arg("-C").arg(base.join("dex")).arg(file.file_name().unwrap_or_default());
    }
    done(&mut pack, "jar")?;
    // Machine code is not packed, so that a phone can use it where it is.
    done(jdk("jar")?.arg("ufM0").arg(&loose).arg("-C").arg(&built).arg("lib"), "jar")?;
    done(Command::new(kit.tools.join(exe("zipalign"))).args(["-P", "16", "-f", "4"]).arg(&loose).arg(&tight), "zipalign")?;
    let (key, new) = key()?;
    done(jdk("java")?.arg("-jar").arg(kit.tools.join("lib").join("apksigner.jar")).args(["sign", "--ks"]).arg(&key).args(["--ks-pass", &format!("pass:{PASS}")]).arg(&tight), "apksigner")?;
    // One phone takes no bundle, so only a build for handing out makes it.
    let bundle = if only.is_none() { Some(bundle(workshop, &base, &built, &dex, &key, |to| link(to, &["--proto-format"]))?) } else { None };
    Ok(Made { apk: tight, bundle, new_key: new.then_some(key) })
}

/// What a build for Android leaves.
pub struct Made {
    pub apk: PathBuf,
    /// What Google Play takes, from which it makes an app for each kind of phone.
    pub bundle: Option<PathBuf>,
    /// The key that signed it, where it was made just now.
    pub new_key: Option<PathBuf>,
}

/// The app as an Android App Bundle: the same parts in the folders that Google names, with
/// looks and manifest in the form of its protocol buffers.
/// https://developer.android.com/guide/app-bundle/app-bundle-format
// @spec PHONE-002
fn bundle(workshop: &Workshop, base: &Path, built: &Path, dex: &[PathBuf], key: &Path, link: impl Fn(&Path) -> Result<String, String>) -> Result<PathBuf, String> {
    let at = |name: &str| workshop.0.join(name);
    let (looks, whole, made) = (at("looks.zip"), at("bundle"), at("app.aab"));
    link(&looks)?;
    let part = whole.join("base");
    for folder in ["manifest", "dex"] {
        make(&part.join(folder))?;
    }
    done(jdk("jar")?.arg("xf").arg(&looks).current_dir(&part), "jar")?;
    let moved = |from: &Path, to: &Path| fs::rename(from, to).map_err(cannot(to));
    moved(&part.join("AndroidManifest.xml"), &part.join("manifest/AndroidManifest.xml"))?;
    for file in dex {
        let to = part.join("dex").join(file.file_name().unwrap_or_default());
        fs::copy(base.join("dex").join(file), &to).map_err(cannot(&to))?;
    }
    let mut native = Vec::new();
    for (name, _, number) in MACHINES {
        let to = part.join("lib").join(name);
        make(&to)?;
        let code = Path::new("lib").join(name).join("liblidra.so");
        fs::copy(built.join(&code), part.join(&code)).map_err(cannot(&to))?;
        // NativeLibraries { directory { path, targeting { abi { alias } } } }
        native.extend(held(1, &[held(1, format!("lib/{name}").as_bytes()), held(2, &held(1, &[8, number]))].concat()));
    }
    let write = |to: PathBuf, what: Vec<u8>| fs::write(&to, what).map_err(cannot(&to));
    write(part.join("native.pb"), native)?;
    // BundleConfig { bundletool { version } }
    write(whole.join("BundleConfig.pb"), held(1, &held(2, b"1.18.3")))?;
    // Google refuses a bundle that names its folders, so each file is named instead.
    let mut all = Vec::new();
    files(&whole, "", &mut all);
    let all: Vec<String> = all.iter().filter_map(|file| file.strip_prefix(&whole).ok()).map(|file| file.to_string_lossy().replace('\\', "/")).collect();
    write(at("bundled.txt"), all.join("\n").into())?;
    done(jdk("jar")?.current_dir(&whole).arg("cfM").arg(&made).arg(format!("@{}", at("bundled.txt").display())), "jar")?;
    done(jdk("jarsigner")?.args(["-sigalg", "SHA256withRSA", "-digestalg", "SHA-256", "-storepass", PASS, "-keystore"]).arg(key).arg(&made).arg(NAMED), "jarsigner")?;
    Ok(made)
}

/// A field of a protocol buffer that holds bytes. None here is longer than 127.
fn held(field: u8, what: &[u8]) -> Vec<u8> {
    [&[field << 3 | 2, what.len() as u8], what].concat()
}

// ---- A phone that is plugged in ----

/// A phone or an emulator that is ready, with the name that its maker gave it.
struct Phone {
    number: String,
    name: String,
}

fn phones(kit: &Kit) -> Result<Vec<Phone>, String> {
    let all = done(kit.adb().args(["devices", "-l"]), "adb")?;
    let mut found = Vec::new();
    for line in all.lines().skip(1) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [number, state, ..] = words[..] else { continue };
        if state == "unauthorized" {
            return Err(format!("The phone {number} does not trust this computer yet.\n  try: unlock it and allow debugging over USB"));
        }
        let name = words.iter().find_map(|word| word.strip_prefix("model:")).unwrap_or(number).replace('_', " ");
        if state == "device" {
            found.push(Phone { number: number.into(), name });
        }
    }
    Ok(found)
}

/// The phone to use: the only one, or the one whose name was given.
// @spec PHONE-004, PHONE-005
fn chosen(kit: &Kit, wanted: Option<&str>, path: &Path) -> Result<Phone, String> {
    let mut all = phones(kit)?;
    let names = all.iter().map(|phone| format!("  --phone \"{}\"\n", phone.name)).collect::<String>();
    if all.is_empty() {
        let window = if cfg!(target_os = "linux") { format!(", or without a phone in a window: lidra run {}", path.display()) } else { String::new() };
        return Err(format!("No phone is plugged in, and no emulator runs.\n  try: turn on USB debugging in the phone's developer options and plug it in{window}"));
    }
    if let Some(wanted) = wanted {
        all.retain(|phone| phone.name.eq_ignore_ascii_case(wanted) || phone.number == wanted);
        if all.is_empty() {
            return Err(format!("There is no phone called {wanted}. These are ready:\n{}", names.trim_end()));
        }
    }
    if all.len() > 1 {
        return Err(format!("Several phones are ready. Say which one:\n{}", names.trim_end()));
    }
    Ok(all.remove(0))
}

/// Builds the app for the phone that is plugged in, opens it there, and prints what the
/// program prints, until it ends. Gives the program's own code.
// @spec PHONE-004
pub fn run(workshop: Workshop, code: &Program, whole: &Whole, wanted: Option<&str>, path: &Path) -> Result<u8, String> {
    let kit = Kit::find()?;
    let phone = chosen(&kit, wanted, path)?;
    let adb = |words: &[&str]| {
        let mut command = kit.adb();
        command.args(["-s", &phone.number]).args(words);
        command
    };
    let machine = done(&mut adb(&["shell", "getprop", "ro.product.cpu.abi"]), "adb")?;
    let file = apk(&kit, &workshop, code, whole, Some(machine.trim()))?.apk;
    let identity = whole.app.identity.as_str();
    if let Err(why) = done(adb(&["install", "-r", "-t"]).arg(&file), "adb") {
        if !why.contains("INSTALL_FAILED_UPDATE_INCOMPATIBLE") {
            return Err(format!("{} did not take the app.\n{why}", phone.name));
        }
        return Err(format!("{} has {identity} from someone with another key, and an app is replaced only with the same one.\n  try: remove the app from the phone, which takes its files with it", phone.name));
    }
    drop(workshop);
    // Only what is said from now on.
    let now = done(&mut adb(&["shell", "date", "+%m-%d\\ %H:%M:%S.000"]), "adb")?;
    done(&mut adb(&["shell", "am", "start", "-S", "-W", "-n", &format!("{identity}/lidra.Main")]), "adb")?;
    let process = || adb(&["shell", "pidof", identity]).output().ok().map(|done| String::from_utf8_lossy(&done.stdout).trim().to_string()).filter(|number| !number.is_empty());
    let of = process().map(|number| format!("--pid={number}"));
    let mut log = adb(&["logcat", "-v", "tag", "-T", now.trim()]);
    log.args(&of).args(["-s", "lidra:V", "lidra_end:V", "AndroidRuntime:E"]);
    let mut log = log.stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|why| format!("Lidra could not start adb: {why}"))?;
    eprintln!("Opened {} on {}. Ctrl-C stops listening, and leaves the app open.", whole.app.name, phone.name);
    let lines = BufReader::new(log.stdout.take().expect("the log is read here"));
    let over = AtomicBool::new(false);
    let log = Mutex::new(log);
    let end = || drop(log.lock().map(|mut log| (log.kill(), log.wait())));
    let code = std::thread::scope(|scope| {
        // A phone that ends an app says nothing in its log.
        scope.spawn(|| {
            let mut gone = 0;
            while !over.load(Relaxed) && gone < 3 {
                std::thread::sleep(Duration::from_secs(1));
                gone = if process().is_some() { 0 } else { gone + 1 };
            }
            end();
        });
        let mut code = 1;
        for line in lines.lines().map_while(Result::ok) {
            let Some((tag, said)) = line.split_once(": ").or_else(|| Some((line.strip_suffix(':')?, ""))) else { continue };
            match tag.trim_end() {
                "I/lidra" => drop(writeln!(std::io::stdout(), "{said}")),
                "I/lidra_end" => {
                    code = said.trim().parse().unwrap_or(1);
                    break;
                }
                _ => eprintln!("{said}"),
            }
        }
        over.store(true, Relaxed);
        code
    });
    Ok(code)
}

/// The app that a program is, as `packages.lid` says, or as it is tried without that.
// @spec PHONE-010
pub fn app_of(app: Option<&App>, name: &str) -> App {
    let mut made = app.cloned().unwrap_or_else(|| App { identity: format!("lidra.trial.{}", name.to_lowercase()), version: "0.0.1".into(), ..App::default() });
    if made.name.is_empty() {
        made.name = name.into();
    }
    made
}
