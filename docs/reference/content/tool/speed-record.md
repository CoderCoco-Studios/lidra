---
title: lidra speed and lidra record
summary: Reference for lidra speed, which times a program's speed blocks, and lidra record, which records a real service's answers for tests to use.
---

Two commands run parts of a program that no other command runs. `lidra speed` runs the `speed` blocks, which tests never run. `lidra record` runs tests against a real service, which tests otherwise never reach.

## lidra speed

### Synopsis

```console
$ lidra speed <file>.lid
```

### Description

`lidra speed` checks the program, then times each `speed` block in the file and in its tests file, and prints the time of each beside its time on the last run.

A `speed` is a named block of code to time: `speed "a year of orders, added up" { total(year()) }`. [Timing code](../testing/speed.md) teaches how to write one. This page is the reference for the command.

The command works like this:

1. It checks the program. It does not run the tests.
2. It builds the speeds as [`lidra build`](build.md) builds a program, with the optimizer on, so the times are those of the finished program.
3. It runs each speed again and again until its middle time settles.
4. It prints one line for each: the words of the speed, the middle time and its spread, and the last time in brackets.
5. It keeps the new times in `.lidra/<file>.speeds`.

A time is printed in the unit that keeps it short: `s`, `ms`, `µs` or `ns`.

`lidra speed` never judges a time. It has no limit to pass, and a slower time is not a failure. The last times are those of this machine, since `.lidra` is not for version control.

### Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | A file of the program. Required. Nothing may follow it |

### Options

`lidra speed` has no options.

### Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| `.lidra/<file>.speeds` | The last time of each speed | The new times. One line for each speed: the time and its spread in nanoseconds, then its words |

If `.lidra` cannot be written, the times are printed all the same, and only the next run's comparison is lost.

### Exit status

| Status | Meaning |
| --- | --- |
| 0 | Every speed was timed |
| 1 | A problem in the program, or a speed that gave back an error or was still running after ten minutes |
| 2 | The program has no `speed`, something follows the file's name, or the tool could not build the program |

### Examples

The first run has nothing to compare with:

```console
$ lidra speed totals.lid
a year of orders, added up                25.2 µs ± 0.6 µs
a year of orders, by day                  121 µs ± 10 µs
adding up, with the year made beforehand  12.5 µs ± 1.9 µs
```

The second shows the last time:

```console
$ lidra speed totals.lid
a year of orders, added up                24.7 µs ± 1.1 µs  (last time 25.2 µs ± 0.6 µs)
a year of orders, by day                  86.1 µs ± 0.9 µs  (last time 121 µs ± 10 µs)
adding up, with the year made beforehand  12.3 µs ± 0.2 µs  (last time 12.5 µs ± 1.9 µs)
```

A program without a speed:

```console
$ lidra speed greet.lid
greet.lid has no speed to run.
  try: speed "what is timed" { ... }, in the file or its tests file
```

## lidra record

### Synopsis

```console
$ lidra record <file>.lid <name>
```

### Description

`lidra record` makes a recording: a file that holds what a real service answered, so that tests can answer from it afterwards. A recording is a kind of stand-in that cannot be wrong about the service, because the service itself wrote it. [Recordings and saved results](../testing/recordings.md) teaches how to write a test with a `Recording`. This page is the reference for the command.

The command:

1. Checks the program.
2. Finds the tests that make `Recording(name: "<name>", ...)`.
3. Runs those tests, and only those, with the recording passing each request on to the real address.
4. Writes each request and its answer, in order, to `recordings/<name>.json` beside the program.

`lidra record` is the only command that lets a test reach a real service. Every other command answers from the file, and a test whose recording does not hold a request fails with the command that records it.

A test may take 60 seconds here, not 10, since a real service takes its time.

Nothing is written when a test stops before it finishes, for example because the service does not answer or a key is missing. The recording then stays as it was. When the tests run to their end and one of their checks fails against the real service, the file is written, the failure is reported, and the exit status is 1: the service said something that the test did not expect, and the recording shows what.

### Keys

A recording names the environment variables that hold its secrets: `keys: ["BANK_KEY"]`. Set them where `lidra record` runs, and only there. The file never holds a secret's value, only its name in braces, and the tests that answer from the file need no key at all.

### Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | A file of the program. Required |
| `<name>` | The name of the recording, as the tests write it. Required. One name for each run |

### Options

`lidra record` has no options.

### Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| `recordings/<name>.json` | No | The requests and answers, with the name and the day of the recording. The folder is made if it is not there |

The file is written beside its place first and then renamed, so nobody reads half a recording. It belongs in version control.

### Exit status

| Status | Meaning |
| --- | --- |
| 0 | The recording was written |
| 1 | A problem in the program, or a test that failed or stopped against the real service |
| 2 | No test uses a recording of that name, the tests asked nothing of it, the name is missing, or the tool could not do its work |

### Environment

| Variable | Effect |
| --- | --- |
| Each name in a recording's `keys` | The secret that the tests send in its place while recording |

### Examples

The bank of these examples is a small server on the same machine, so that every step can be repeated. The test is the one on [Recordings and saved results](../testing/recordings.md#recording-a-real-service).

```console
$ BANK_KEY=s3cr3t lidra record wallet.lid bank
Recorded 3 requests of 1 test in recordings/bank.json
```

The file holds one line for each request:

```json
{"name":"bank","recorded":"2026-12-30","asked":[
{"method":"GET","path":"/balance?of=ann","headers":{"x-key":"{BANK_KEY}"},"body":"","status":200,"gave":{"server":"BaseHTTP/0.6 Python/3.13.18","date":"Wed, 30 Dec 2026 02:25:58 GMT","content-type":"application/json","content-length":"30"},"answer":"{\"owner\": \"ann\", \"amount\": 10}"},
...
]}
```

Without the key, the test stops and nothing is recorded:

```console
$ lidra record wallet.lid bank
wallet.tests.lid:3:1: this test stopped before it finished
  test tells_truth {
  ^
  core.lid:537:43: BANK_KEY is not set, and this recording needs it. Set it only where lidra record runs.
  bank was asked:
    GET /balance  failed
  rule tells_truth: The balance shown is the one the bank gives.
  module Wallet: Show what is in the bank, and pay from it.
```

When the service does not answer, the recording is left as it was:

```console
$ BANK_KEY=s3cr3t lidra record wallet.lid bank
wallet.tests.lid:3:1: this test stopped before it finished
  test tells_truth {
  ^
  core.lid:545:26: http://127.0.0.1:8765/balance?of=ann could not be used: nothing answers there. The recording is as it was.
  bank was asked:
    GET /balance  failed
  rule tells_truth: The balance shown is the one the bank gives.
  module Wallet: Show what is in the bank, and pay from it.
```

A name that no test uses:

```console
$ lidra record wallet.lid shop
no test of wallet.lid uses a recording called shop. They use: bank.
```

## See also

- [Timing code](../testing/speed.md)
- [Recordings and saved results](../testing/recordings.md)
- [Mocks](../testing/mocks.md)
- [lidra test](test.md)
- [Environment variables and files](environment.md)
