//! An app in a window of its own: docs/intent/window. These need the packages xvfb,
//! xdotool and libwebkitgtk-6.0-4. The part for Windows is in window_windows.rs.
#![cfg(target_os = "linux")]

mod common;
use common::*;
use std::process::Command;

const NOTES: &str = include_str!("window/notes.lid");

/// The app, built, in a folder of its own.
fn built(code: &str) -> Folder {
    let folder = Folder::with("try.lid", code);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}{}", built.out, built.err);
    folder
}

/// Closes a window as its close button does. No program that manages windows runs here.
const CLOSE: &str = "import ctypes as c, sys
x = c.CDLL('libX11.so.6')
x.XOpenDisplay.restype = c.c_void_p
x.XInternAtom.restype = c.c_ulong
x.XInternAtom.argtypes = [c.c_void_p, c.c_char_p, c.c_int]
class Message(c.Structure):
    _fields_ = [('type', c.c_int), ('serial', c.c_ulong), ('sent', c.c_int), ('display', c.c_void_p), ('window', c.c_ulong), ('kind', c.c_ulong), ('format', c.c_int), ('data', c.c_long * 5), ('rest', c.c_long * 24)]
screen = c.c_void_p(x.XOpenDisplay(None))
window = c.c_ulong(int(sys.argv[1]))
message = Message(33, 0, 1, screen, window, x.XInternAtom(screen, b'WM_PROTOCOLS', 0), 32)
message.data[0] = x.XInternAtom(screen, b'WM_DELETE_WINDOW', 0)
x.XSendEvent(screen, window, 0, 0, c.byref(message))
x.XSync(screen, 0)
";

/// Runs the app on a display that nobody sees, while a shell script does what a person
/// would. `window NAME` waits for a window with that title.
fn seen(folder: &Folder, script: &str) -> Ran {
    seen_on("1280x900", folder, script)
}

fn seen_on(size: &str, folder: &Folder, script: &str) -> Ran {
    folder.write("xdg-open", "#!/bin/sh\nprintf '%s' \"$1\" > opened.txt\n");
    folder.write("close.py", CLOSE);
    folder.write(
        "person.sh",
        format!(
            "chmod +x xdg-open\nexport PATH=\"$PWD:$PATH\" HOME=\"$PWD\" LC_ALL=C.UTF-8 WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 GTK_A11Y=none\nunset XDG_STATE_HOME\n\
             window() {{ at=$(timeout 20 xdotool search --sync --onlyvisible --name \"^$1\\$\" | head -1); [ -n \"$at\" ] || echo \"no window called $1\"; xdotool windowfocus --sync $at; }}\n\
             shut() {{ python3 close.py $at; }}\n\
             start() {{ ./try 2>> errors.txt & app=$!; }}\n\
             finish() {{ for i in $(seq 100); do kill -0 $app 2>/dev/null || break; sleep 0.1; done; kill $app 2>/dev/null && echo 'still there'; wait $app; echo \"code $?\"; }}\n{script}\n"
        ),
    );
    let mut ran = ran(Command::new("xvfb-run").args(["-a", "-s", &format!("-screen 0 {size}x24"), "sh", "person.sh"]).current_dir(&folder.0).env_remove("LIDRA_ON"));
    ran.err += &std::fs::read_to_string(folder.0.join("errors.txt")).unwrap_or_default();
    ran
}

// @spec WINDOW-002, WINDOW-010, WINDOW-020, WINDOW-021, WINDOW-023, WINDOW-024
#[test]
fn an_app_has_a_window_of_its_own() {
    let folder = built(NOTES);
    let ran = seen(
        &folder,
        "start; window Empty; sleep 0.5
xdotool getwindowgeometry $at | grep Geometry
for one in /proc/$app/fd/*; do readlink $one; done | sed -n 's/socket:.\\(.*\\)./\\1/p' > mine.txt
awk '$4 == \"0A\" { print $10 }' /proc/net/tcp* | grep -Fxf mine.txt && echo 'a port is open'
xdotool key Tab Tab; xdotool type Milk; xdotool key Return; window 'Kept 1'
xdotool type Eggs; xdotool key Return; window 'Kept 2'
xdotool key alt+Left; window Empty
xdotool type Bread; xdotool key Return; window 'Kept 1'; xdotool click 8; window Empty
xdotool windowsize --sync $at 700 500; sleep 0.5; shut; finish
start; window Empty; xdotool getwindowgeometry $at | grep Geometry; shut; finish",
    );
    assert_eq!(ran.out, "  Geometry: 1000x700\nsaved 1\nsaved 2\nsaved 0\nsaved 1\nsaved 0\nover\ncode 0\n  Geometry: 700x500\nover\ncode 0\n", "{}", ran.err);
}

const FILM: &str = include_str!("window/film.lid");

// @spec WINDOW-011, WINDOW-021, WINDOW-026
#[test]
fn a_window_shows_packed_files_and_only_the_addresses_allowed() {
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().to_string();
    let folder = Folder::with("try.lid", FILM.replace("PORT", &door));
    folder.write("film.webm", std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/page/film.webm")).unwrap());
    let made = folder.lidra(&["build", "try.lid"]);
    assert_eq!(made.code, 0, "{}{}", made.out, made.err);
    let ran = seen_on(
        "800x600",
        &folder,
        &format!(
            "python3 -m http.server {door} > asked.txt 2>&1 & server=$!; sleep 0.5
start; window 'ready 3'; xdotool getwindowgeometry $at | grep Geometry
xdotool key Tab space Tab ctrl+v; window 'a word'
xdotool mousemove 72 255 click 1; window ended
shut; finish; kill $server
grep -o 'GET [^ ]*' asked.txt"
        ),
    );
    assert_eq!(ran.out, "  Geometry: 800x600\ncode 0\nGET /near.png\n", "{}", ran.err);
}

// @spec WINDOW-025
#[test]
fn a_bug_that_ends_the_program_stays_in_the_window_until_it_is_closed() {
    let folder = built(&NOTES.replace("Adder()\n    for", "Words(broken(0))\n    for").replace("fn main", "fn broken(n: Int) -> Text {\n  if n == 0 { bug \"zero is bad\" }\n  \"fine\"\n}\n\nfn main"));
    let ran = seen(&folder, "start; window Try; sleep 1.5; kill -0 $app && echo 'still shown'; import -window root shown.png 2>/dev/null; shut; finish");
    assert_eq!(ran.out, "still shown\ncode 101\n", "{}", ran.err);
    assert!(ran.err.contains("zero is bad"), "{}", ran.err);
}

// @spec WINDOW-003, WINDOW-004
#[test]
fn with_no_web_view_the_app_opens_in_the_browser() {
    let folder = built(NOTES);
    folder.write("libwebkitgtk-6.0.so.4", "nothing");
    let ran = seen(&folder, "export LD_LIBRARY_PATH=\"$PWD\"; ./try > said.txt 2> errors.txt & app=$!; for i in $(seq 50); do [ -s opened.txt ] && break; sleep 0.1; done; cut -c1-17 opened.txt; kill $app");
    assert_eq!(ran.out, "http://127.0.0.1:\n", "{}", ran.err);
    assert!(ran.err.starts_with("This program shows its window through WebKitGTK, which is not on this system, so it opens in the browser. Install the package libwebkitgtk-6.0-4"), "{}", ran.err);
}

// @spec WINDOW-030, WINDOW-031, WINDOW-033
#[test]
fn an_app_that_names_no_place_opens_in_a_window_where_there_is_a_desktop() {
    let folder = built(&NOTES.replace(" on window", ""));
    let browser = "for i in $(seq 100); do [ -s opened.txt ] && break; sleep 0.1; done; cut -c1-17 opened.txt; rm opened.txt; kill $app; wait $app 2>/dev/null";
    let ran = seen(
        &folder,
        &format!("start; window Empty; ls opened.txt 2>/dev/null; shut; finish
LIDRA_ON=page ./try > said.txt 2>> errors.txt & app=$!; {browser}
env -u DISPLAY -u WAYLAND_DISPLAY ./try > said.txt 2>> errors.txt & app=$!; {browser}
cut -c1-32 said.txt"),
    );
    assert!(!ran.err.contains("This program"), "nothing is missing here: {}", ran.err);
    assert_eq!(ran.out, "over\ncode 0\nhttp://127.0.0.1:\nhttp://127.0.0.1:\nShowing Try at http://127.0.0.1:\n", "{}", ran.err);
}

/// The project's file may say that the app is only for the web.
// @spec PKG-047
#[test]
fn an_app_of_a_project_that_builds_only_a_page_is_run_in_the_browser() {
    let folder = built(&NOTES.replace(" on window", ""));
    // The browser is told of a page, or the window comes.
    let script = format!(
        "run() {{ \"{}\" run try.lid $1 $2 > said.txt 2>> errors.txt & app=$!; }}
page() {{ for i in $(seq 300); do [ -s opened.txt ] && break; sleep 0.1; done; cut -c1-17 opened.txt; rm opened.txt; pkill -P $app; wait $app 2>/dev/null; }}
export LIDRA_CACHE=\"{}\"
run; page
run --on window; window Empty; shut; finish
export LIDRA_ON=window; run; window Empty; shut; finish; unset LIDRA_ON
printf 'project Try\\n  builds native, page\\n' > project.lid; run; window Empty; shut; finish",
        env!("CARGO_BIN_EXE_lidra"),
        env!("CARGO_TARGET_TMPDIR")
    );
    folder.write("project.lid", "project Try\n  builds page\n");
    let ran = seen(&folder, &script);
    assert_eq!(ran.out, "http://127.0.0.1:\ncode 0\ncode 0\ncode 0\n", "{}", ran.err);
}

// @spec WINDOW-001
#[test]
fn an_app_can_list_a_window_among_its_layers() {
    let folder = Folder::with("try.lid", NOTES.replace("on window", "on   page ,window"));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
    assert!(checked.out.contains("window yes."), "{}", checked.out);
    let page = folder.lidra(&["build", "try.lid", "--page"]);
    assert_eq!(page.code, 0, "{}{}", page.out, page.err);
}
