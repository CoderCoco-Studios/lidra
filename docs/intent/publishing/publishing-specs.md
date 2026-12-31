---
prefix: PUB
---
# Publishing Specs

Design: [publishing-design.md](publishing-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Making a package

- [x] **PUB-001**: The tool shall read from `project.lid` a `publishes` line with a package's name and version, and under it a `license` and any number of `module` lines.
- [x] **PUB-002**: A package shall offer what is exported by the module that the `project` line names and by those of its `module` lines, and nothing else.
- [x] **PUB-003**: If something that a package offers needs a type or an error that the package does not offer, then the checker shall reject it, naming it.
- [x] **PUB-004**: If a folder with a `publishes` line holds an `app`, then the checker shall reject it.
- [x] **PUB-005**: If a package needs a newer Lidra than the tool is, then the tool shall refuse the package and say which version it needs.

## Using a package

- [x] **PUB-010**: `lidra add lidra` with a name shall write a `lidra` line with the package's highest version that is not withdrawn, or the version given, and fetch it.
- [x] **PUB-011**: The checker shall take `import ... from lidra "name"`, and with `module "Name"` from that module of the package, as it takes an import of a file of the program.
- [x] **PUB-012**: `lidra guide lidra` with a package's name shall print what the package offers, with its goals and rules.
- [x] **PUB-013**: When `lidra add` or `lidra update` fetches a Lidra package in which every library of another language is sealed, or that has none, it shall run the package's tests once, without access, and report one that fails.
- [x] **PUB-014**: Where a `lidra` line has `from` with an `https` address or a folder, the tool shall take the package from there.
- [x] **PUB-015**: `lidra find` with words shall list the packages in the GitHub repositories with the topic `lidra-package` that match them, each with its newest version.

## What a package brings

- [x] **PUB-020**: If a Lidra package imports, directly or through another Lidra package, a library that is not sealed or is `unsafe`, and the program's import of the package does not say the same `access` or `unsafe`, then the checker shall reject the import, naming the library and the line to add.
- [x] **PUB-021**: If something that a Lidra package needs wants install scripts and the package's line in the program has no `scripts`, then the checker shall reject the line, naming what wants them and showing the line to add.
- [x] **PUB-022**: The tool shall run nothing of a Lidra package while it fetches it.
- [x] **PUB-024**: Where a library of another language is used by a package and not by the program, the tool shall take its typings from the package, and write none for the program. Where both use it, the program's typings shall come first.
- [x] **PUB-025**: If a package brings a file of Python or Java of its own, then the tool shall refuse it.
- [x] **PUB-026**: If a test of the program can reach the network through a library that a package brings, and the program's import of the package has no `test real` with a reason, then the checker shall reject the test.
- [x] **PUB-023**: `lidra intent` shall list each Lidra package with the goal that its import serves and every library of another language that it brings.

## Versions

- [x] **PUB-030**: If a package's version is lower than the changes since its last published version call for, then `lidra publish` shall refuse it, naming the lowest version allowed and each change that calls for it.
- [x] **PUB-031**: The tool shall count as calling for a new first number: something offered that is gone or has another shape, a new error of a function, a new field or case of a type, a rule of an offered module that is gone or worded differently, and an `access`, `unsafe` or `scripts` that a program must newly allow, as the lines under the package's imports say it. The `access` of a library in C, Rust or Go shall not count.
- [x] **PUB-032**: While a package's version is below 1.0.0, the tool shall count as calling for a new second number what would otherwise call for a new first one.
- [x] **PUB-033**: `lidra update` shall show for each newer version of a Lidra package the changes that PUB-031 lists.
- [x] **PUB-034**: Where several packages ask for versions of one Lidra package with the same first number, the tool shall take the highest that is asked for. Where the first numbers differ, or below 1.0.0 the second ones, it shall build in one of each, and their types shall not be interchangeable.
- [x] **PUB-035**: Where a program and its packages ask for versions of one package of another language with the same first number, the tool shall take the highest that is asked for. If the first numbers differ, then the tool shall refuse the program and name who asks for each.

## Publishing

- [x] **PUB-040**: `lidra publish` shall print the version, what changed, the commit and the files, and change nothing anywhere.
- [x] **PUB-041**: If a file of the package is not committed, or its commit is not in the online repository, then `lidra publish` shall refuse.
- [x] **PUB-042**: If a test of the package fails, or a rule has no test, then `lidra publish` shall refuse.
- [x] **PUB-043**: If the version is already published, a package line names a folder, or `license` is missing, then `lidra publish` shall refuse.
- [x] **PUB-044**: If a file of the package looks like a secret, is a link, lies in a `.lidra` folder, or has a name that some supported system cannot hold, then `lidra publish` shall refuse and name it.
- [x] **PUB-045**: `lidra publish --now` shall do all that `lidra publish` does and, where that refuses nothing, push the version's tag with the person's own Git access.
- [x] **PUB-046**: The MCP tool of `lidra` shall not offer `publish`.
- [x] **PUB-047**: `lidra publish --withdraw` with a version and a reason shall write a `withdrawn` line, and once it is published `lidra add` shall pass over that version and `lidra update` shall show the reason to a program that uses it.
- [x] **PUB-048**: If a package has no `needs lidra` line, then `lidra publish` shall refuse, showing the line to add.
- [x] **PUB-049**: `lidra publish` shall run the tests on the files of the commit alone.

## Fetching

- [x] **PUB-050**: The tool shall write to `packages.lock` each Lidra package with its version and a SHA-256 of the names and contents of its files as Git holds them, the same on every system.
- [x] **PUB-051**: If a fetched Lidra package does not have the fingerprint in the lock, then the tool shall stop and name it.
- [x] **PUB-052**: The tool shall fetch Lidra packages with the Git on the machine, and if there is none, say how to install it.
- [x] **PUB-053**: The tool shall take the names of Lidra packages without regard to capital letters, and write them small.
- [x] **PUB-054**: If a `lidra` line's name has no `/` and the line has no `from`, then the checker shall reject it.
- [x] **PUB-055**: Each fingerprint of a Lidra package in the lock shall begin with the number of the method that made it.
- [x] **PUB-057**: If the program's own line asks for a lower version of a Lidra package than another package needs, then the tool shall refuse, naming both.
- [x] **PUB-058**: If a fetched Lidra package holds a link, or a file whose name leads out of the package, then the tool shall refuse it.
- [x] **PUB-056**: `lidra publish` shall say that others may keep copies of what it publishes, as its license allows.

## An index

- [D] **PUB-060**: Where the index lists a package's version, the tool shall fetch the index's copy, and the author's repository when the copy cannot be reached.
- [D] **PUB-061**: If the index's fingerprint of a version differs from what the tool fetched or from the lock, then the tool shall stop and name the package.
- [D] **PUB-062**: The tool shall ask the index only about packages on its public list.
- [D] **PUB-063**: If a listed package's repository is no longer the one that the index knows by GitHub's number, then the index shall take no new version until a person has allowed it.
