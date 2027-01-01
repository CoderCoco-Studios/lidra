# Outside specs

Design: [outside-design.md](outside-design.md). "Reject" means report a problem and not
run the program. All are in phase 4.

## Network: asking

- [x] **OUT-001**: `net.get(address)` and `net.post(address:, body:)` shall give the text of the answer, and fail with `NetworkError(address:, status:, why:)` when none comes, when its status is not from 200 to 299, or when it is not text.
- [x] **OUT-002**: `net.ask(request)` shall send the method, headers and body given and give an `Answer` with `status`, `headers` and `body` for any status, failing only when no answer comes.
- [x] **OUT-003**: If the certificate of an `https` address is not one the system trusts, then the call shall fail, and nothing in Lidra shall switch this off.
- [x] **OUT-004**: If code uses a `system.Network` made by `only(host)` to reach another host, itself or by a redirect, then the call shall fail and nothing shall be sent there.
- [x] **OUT-005**: `net.download(address:, into:)` shall write the answer to the `Writer` as it comes, without holding it all in memory, and nothing when the status is not from 200 to 299.
- [x] **OUT-006**: `net.connect(address)` shall open a WebSocket that `with` closes, with `send(text)` and `messages()`, which ends when the other side closes.
- [x] **OUT-007**: When `main` asks for a `system.Network` and the system has no library to reach it with, the program shall say what to install and end before `main` runs.
- [x] **OUT-008**: While a call waits for the network, a stop or a time limit shall end the wait.

## Network: answering

- [x] **OUT-010**: `net.serve(port:, answer:)` shall listen on this machine only, and with `to: Everyone` on every address, and call `answer` with a `Request` for each request that arrives, each as a task, up to a limit at once.
- [x] **OUT-011**: `serve` shall send the `Answer` given, refuse with status 400 what is not HTTP and with 413 a body over its `largest:`, and fail with `NetworkError` when it cannot listen.
- [x] **OUT-012**: If a `system.Network` made by `only` is used to `serve`, then the call shall fail.

## Files

- [x] **OUT-020**: `read_bytes`, `write_bytes`, `add_to`, `list`, `about`, `exists`, `copy`, `move`, `remove` and `make_folder` shall do what the design says, each listing `NoSuchFile` where it needs a file and `FileError` where it can fail.
- [x] **OUT-021**: `write_text` and `write_bytes` shall leave either the old file or the whole new one, whenever the program or machine stops.
- [x] **OUT-022**: `remove` shall take a file or an empty folder. `remove_all` shall take a folder with all it holds, and fail on a `system.Files` not made by `inside` or `of_app`.
- [x] **OUT-023**: If a name inside an `inside` folder is a link that leads out of it, then using it shall fail.
- [x] **OUT-024**: `files.of_app(name)` shall give the `system.Files` of the folder in which the system keeps what an app of that name saves for this person, made when it is first written to.
- [x] **OUT-025**: `files.edit(name)` shall open a file that is there as an `Editor`, for `with`, and fail with `NoSuchFile` when there is none.
- [x] **OUT-026**: `files.create_new(name)` shall give a `Writer` for a new file, and fail with `AlreadyThere` and change nothing when a file has that name, also when two programs try at once.
- [x] **OUT-027**: `read(count)`, `go_to(place)`, `place` and `size` on a `Reader` and an `Editor` shall read from, move and tell the place in the file in bytes, together with `lines()`.
- [x] **OUT-028**: An `Editor`'s `write`, `write_line` and `write_bytes` shall write over what is at its place and move it, making the file longer where they pass its end, with zeros before a place past the end. `cut(at:)` shall drop everything from that byte on.
- [x] **OUT-029**: `keep()` on a `Writer` and an `Editor` shall return when the disk has what was written, and fail with `FileError` when it could not be.

## Settings, chance, programs, terminal

- [x] **OUT-030**: `settings.variable(name)` shall give an `Option` of an environment variable's text, and `settings.system` one of `Linux`, `Mac`, `Windows` or `Web`.
- [x] **OUT-031**: `whole`, `pick`, `shuffled`, `bytes` and `id` on a `system.Random` shall draw from the system's secure source, every outcome being equally likely.
- [x] **OUT-032**: `Dice(seed)` shall be data whose `rolled(range)` gives the number and the next dice, the same for the same seed on every system.
- [x] **OUT-040**: `programs.run(name, words:, typed:)` shall start the program with those words and no shell, and give its `code`, `printed` and `complained`, failing with `ProgramError` only when it cannot be started or its output is not text.
- [x] **OUT-041**: `programs.start(name, words:)` shall give a running program whose `lines()` come as they are printed, and `with` shall end it.
- [x] **OUT-042**: If a `system.Programs` made by `only(name)` is used for another program, then the call shall fail.
- [x] **OUT-050**: `terminal.complain(text)` shall write a line to standard error, `terminal.ask(text)` print the text and give the next line typed or `None` at the end, and `terminal.lines()` go through the lines typed.

## Mock forms

- [x] **OUT-060**: `system.Network.mock(answers, never_answers:)` shall answer each address listed with its text, wait for ever on each in `never_answers`, and fail for any other. With `by: answer`, it shall ask the function about every address not listed. `asked()` shall list the requests in order.
- [x] **OUT-061**: `system.Files.mock(files, full: true)` shall fail every write as a full disk does.
- [x] **OUT-062**: `system.Random.mock(seed:)`, `system.Programs.mock(answers)` and `system.Settings.mock(words:, variables:)` shall give the same results in every run and reach nothing real.
- [x] **OUT-063**: A `typing` test shall give `main` a mock form of every access here that reaches nothing.
