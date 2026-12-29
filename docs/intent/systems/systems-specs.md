---
prefix: SYS
---
# Systems Specs

Design: [systems-design.md](systems-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Which systems

- [x] **SYS-001**: The tool and the programs it builds shall run on Linux x64 with glibc 2.34 or later, and Windows 11 x64, and be built for macOS 15 or later on Apple silicon.
- [x] **SYS-002**: While the tests do not run on a system, the tool shall say there that Lidra is not tested on it yet, and go on.
- [x] **SYS-003**: A program built on Windows shall run on a Windows 11 on which nothing else is installed, unless it needs a runtime of another language.

## Windows

- [x] **SYS-010**: On Windows, tasks, time limits and `Locked` shall do what they do on Linux.
- [x] **SYS-011**: On Windows, `Network` shall use WinHTTP, and the page and served programs shall use Winsock.
- [x] **SYS-012**: When a program ends on Windows, in any way, every helper and other program that it started and still holds shall end too.
- [x] **SYS-013**: When a program starts another on Windows, each word shall arrive exactly as given. If a word cannot be given safely to a `.bat` or `.cmd` file, then the start shall fail.
- [x] **SYS-014**: Ctrl-C and closing the window shall end a program on Windows as a signal does on Linux, with the same cleaning up.
- [x] **SYS-015**: On Windows, a program's text shall reach a console as UTF-8, and terminal views shall work in Windows Terminal and in the older console.
- [x] **SYS-016**: If a file's name cannot exist on Windows, then using it there shall give a `FileError` that says so.
- [x] **SYS-017**: If a name inside an `inside` folder leads out of it through a link of any kind that Windows has, then using it shall fail.
- [x] **SYS-018**: On Windows, a file's path may be longer than 260 characters.
- [x] **SYS-019**: On Windows, a sealed library shall be held to its import's access lines, and shall reach files by the same names, as on Linux.

## The same answers

- [x] **SYS-020**: The functions of the standard library that work with `Float` shall give the same bits on every system.
- [x] **SYS-021**: The tool shall read a `.lid` file with Windows line ends as one with `\n`, and write only `\n`.
- [x] **SYS-022**: `files.list` shall give names in the same order on every system.
- [x] **SYS-023**: On Windows, a page shall open in the program that `BROWSER` names, or else in the browser that the person chose for the system.

## What a program can run on

- [x] **SYS-030**: If something that a program can reach is known not to work on one of the systems, then `lidra check` shall name the system, what is in the way, and its line.
- [x] **SYS-031**: Where `packages.lid` has `builds` with `linux`, `mac` or `windows`, the checker shall reject a program that is known not to work there.

## Getting and handing on

- [x] **SYS-040**: The install line shall put the tool in the person's own folder without an administrator's rights, after checking its fingerprint.
- [x] **SYS-054**: If the person's shell does not look in the tool's folder, then the install line shall make new terminals look there: through the person's Path on Windows, and through one line in the file of their shell on Linux, written once.
- [x] **SYS-055**: If that file cannot be written, then the install line shall print the line to add, and the tool shall still be installed.
- [x] **SYS-041**: `lidra upgrade` shall replace the tool with the newest version, after checking its fingerprint, and leave the old one if anything fails.
- [x] **SYS-045**: When `lidra version` is used, the tool shall print `lidra` and its version, and nothing else.
- [x] **SYS-046**: If this version is the newest, or there is no download for this system, then `lidra upgrade` shall say so and change nothing.
- [x] **SYS-047**: Where `LIDRA_FROM` names an address, the install line and `lidra upgrade` shall fetch from there. They shall take `http` only from this machine.
- [ ] **SYS-048**: When the owner starts a release, GitHub shall build the files of the release, install them on machines without Clang, run a sample there, and leave the release as a draft.
- [x] **SYS-049**: If the release's version is not the tool's own, or the Linux tool needs a newer glibc than 2.34, then no release shall be made.
- [x] **SYS-053**: Every download shall hold Lidra's license, its exception for programs, and the notices of the work of others inside.
- [ ] **SYS-056**: The version of a release shall follow from the commits since the last one, or from the number the owner picks to raise. The first release shall have the tool's own version. If no commit since the last release counts, then no release shall be made.
- [ ] **SYS-057**: When the trials of a release pass, its version shall be in `main`, where the tool reads its own.
- [ ] **SYS-058**: The text of a release shall be a summary by Claude and every change under it. If there is no summary, then the release shall be made without one.
- [x] **SYS-042**: If Clang is missing on Windows, then the tool shall name the package that brings its headers and libraries too.
- [x] **SYS-043**: `lidra build --sign` shall sign the program with the author's certificate through the system's own tools, and fail when there is none.
- [x] **SYS-044**: The tool shall never read a certificate or a password from a file of the program.

## Testing

- [x] **SYS-050**: The quick set shall run on Windows once a day when `main` has changed, and all tests on Linux and Windows before a release. No test shall run on macOS unless a person starts it.
- [x] **SYS-051**: The tests shall compare what every sample and its tests print on another system with what they print on Linux, letter by letter.
- [D] **SYS-052**: `lidra build --for` with a system shall build a program for that system on another.
