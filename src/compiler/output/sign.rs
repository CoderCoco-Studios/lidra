//! Signs a built program with its author's certificate, through the system's own tools.
//! The certificate stays where the system keeps it, and Lidra never sees it.

use crate::shared::names::HERE;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

/// One tool to run, and what a person without what it needs is told.
struct Step {
    tool: &'static str,
    words: Vec<String>,
    /// What it prints when it went well, where its exit code does not say so.
    says: Option<&'static str>,
    needs: &'static str,
}

const CODESIGN: &str = "a \"Developer ID Application\" certificate in the keychain, from developer.apple.com";
const NOTARY: &str = "your Apple account, which this keeps in the keychain: xcrun notarytool store-credentials lidra";
const SIGNTOOL: &str = "signtool from the Windows SDK, in PATH, and a certificate for signing code in your own certificate store";

/// What signs a file on a system. The archive is a place for what Apple is sent.
fn steps(system: &str, file: &str, archive: &str) -> Option<Vec<Step>> {
    let step = |tool, words: &[&str], says, needs| Step { tool, words: words.iter().map(|word| word.to_string()).collect(), says, needs };
    match system {
        "mac" => Some(vec![
            step("codesign", &["--force", "--options", "runtime", "--timestamp", "--sign", "Developer ID Application", file], None, CODESIGN),
            step("ditto", &["-c", "-k", file, archive], None, CODESIGN),
            step("xcrun", &["notarytool", "submit", archive, "--keychain-profile", "lidra", "--wait"], Some("status: Accepted"), NOTARY),
        ]),
        "windows" => Some(vec![step("signtool", &["sign", "/a", "/fd", "SHA256", "/tr", "http://timestamp.digicert.com", "/td", "SHA256", file], None, SIGNTOOL)]),
        _ => None,
    }
}

/// Signs a file where it stands. `room` is a folder for what is needed on the way.
// @spec SYS-043, SYS-044
pub fn sign(file: &Path, room: &Path) -> Result<(), String> {
    let archive = room.join("signed.zip");
    let Some(steps) = steps(HERE, &file.to_string_lossy(), &archive.to_string_lossy()) else {
        return Err("Programs are signed on macOS and Windows alone, and Linux asks for no signature.\n  try: the same without --sign".into());
    };
    for step in steps {
        let failed = |why: &str| format!("Lidra could not sign the program: {why}\n  It needs {}.", step.needs);
        let done = match Command::new(step.tool).args(&step.words).output() {
            Ok(done) => done,
            Err(why) if why.kind() == ErrorKind::NotFound => return Err(failed(&format!("{} is not there", step.tool))),
            Err(why) => return Err(failed(&format!("{}: {why}", step.tool))),
        };
        let said = String::from_utf8_lossy(&done.stdout).into_owned() + &String::from_utf8_lossy(&done.stderr);
        if !done.status.success() || step.says.is_some_and(|good| !said.contains(good)) {
            return Err(failed(&format!("{} said:\n{}", step.tool, said.trim())));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec SYS-044
    #[test]
    fn no_tool_is_given_a_certificate_or_a_password() {
        for system in ["mac", "windows"] {
            for step in steps(system, "shop", "shop.zip").unwrap() {
                for word in ["/f", "/p", "--password", "--key", "--keychain"] {
                    assert!(!step.words.iter().any(|known| known == word), "{} {word}", step.tool);
                }
            }
        }
        assert!(steps("linux", "shop", "shop.zip").is_none());
    }
}
