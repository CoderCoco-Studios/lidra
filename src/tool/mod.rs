//! The commands of `lidra`, and what they keep between runs. `command` chooses the command, and `main.rs` only starts it.

/// `lidra add`, `remove` and `update`: the packages of the program in this folder.
pub mod add;
/// `lidra cover --break`: changes one line at a time, and asks whether the tests notice.
pub mod breaks;
/// Turns a checked program into something that runs: for this machine, as WebAssembly or a page, or for a phone.
pub mod build;
/// The lines of a program that differ from the main branch in Git.
pub mod changed;
/// Which command was typed after `lidra`, and what it runs.
pub mod command;
/// `lidra cover`: what no test runs, and how much every rule, line and branch is.
pub mod cover;
/// `lidra debug`: runs a program in a debugger that shows its values as Lidra writes them.
pub mod debug;
/// Compares two versions of a package written in Lidra: what those who use it would notice, and the lowest version number that says so.
pub mod differ;
/// `lidra debug --editor`: stands between an editor and GDB or LLDB, builds the program and shows its values as Lidra writes them.
pub mod editor;
/// `lidra guide`: the pages of the agent kit, the library's own words, and examples.
pub mod guide;
/// Gets a program ready to check: reads its file and every file it imports, with Lidra's own library.
pub mod load;
/// `lidra mcp`: the tool's commands for an AI app, over the Model Context Protocol.
pub mod mcp;
/// What may follow `lidra check`, `lidra test` and `lidra cover`.
pub mod options;
/// Runs a program's tests, and says what went wrong in the ones that fail.
pub mod prove;
/// `lidra publish` and `lidra find`: sharing a package written in Lidra through the Git repository that it lives in.
pub mod publish;
/// Recordings of real services: what a test asks of one, how one is made, and the mocks that are held to them.
pub mod recordings;
/// The report of a run of tests that build servers read, in the JUnit XML format.
pub mod report;
/// Saved results: the texts beside a program that its tests compare with.
pub mod saved;
/// Gives out the folder of a page from this machine, for `lidra run --on web`.
pub mod serve;
/// `lidra speed`: how long a program's own `speed` blocks take on this machine.
pub mod speed;
/// `lidra version` and `lidra upgrade`: which release this is, and taking the newest one in its place.
pub mod upgrade;
/// `lidra test --watch`: runs a program's tests again whenever something it is made of is saved.
pub mod watch;
