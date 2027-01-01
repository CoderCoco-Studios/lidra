---
title: Bytes
summary: The Bytes type: making and taking apart byte values, numbers in either byte order, hex and base64, fingerprints, and single-byte work on files.
---

A `Bytes` value is a run of bytes, each a number from 0 to 255. It is what a file holds when it is not text, what a network answer's body is, and what a fingerprint or a key is made of. Like every value in Lidra it never changes: each function gives a new `Bytes`.

`Bytes` is data. Two values compare with `==`, a `Bytes` can be a field of a record, and in [JSON](json.md) it is written as text in base64. It needs no access, and everything on this page runs the same on every system.

## How to read the signatures

Signatures are shown as the library declares them in `core.lid`. `fn Bytes.take(most: Int) -> Bytes` is a method of a value: `bytes.take(4)`. `fn Bytes..from_hex` with two dots is a function of the type itself: `Bytes.from_hex("504b")`. A signature without parentheses, such as `fn Bytes.count -> Int`, is read without them.

## Summary

| To | Write | Gives |
| --- | --- | --- |
| Make bytes from text | `"Tea".bytes` | `Bytes`, the text in UTF-8 |
| Make bytes from numbers | [`Bytes.from_list([80, 75])`](#bytesfrom_list) | `Bytes` |
| Make bytes from one number | [`Bytes.from_number(number:, size:, order:)`](#bytesfrom_number) | `Bytes` |
| Read hex or base64 | [`Bytes.from_hex`](#bytesfrom_hex), [`Bytes.from_base64`](#bytesfrom_base64) | `Bytes`, or `NotBytes` |
| Count | [`count`](#bytescount), [`is_empty`](#bytesis_empty) | `Int`, `Bool` |
| Read one byte | `bytes[0]` | `Option<UInt8>` |
| Take a part | [`take`](#bytestake), [`drop`](#bytesdrop) | `Bytes` |
| Join two | [`joined`](#bytesjoined) | `Bytes` |
| Read a number | [`number(at:, size:, order:, signed:)`](#bytesnumber) | `Option<Int>` |
| Turn into text | [`to_text`](#bytesto_text), [`to_hex`](#bytesto_hex), [`to_base64`](#bytesto_base64) | `Text` |
| Fingerprint | [`sha256`](#bytessha256) | `Bytes`, 32 of them |
| Seal with a key | [`sealed_with`](#bytessealed_with) | `Bytes`, 32 of them |

| Type or error | Is |
| --- | --- |
| [`ByteOrder`](#byteorder) | `Big` or `Little`: which end of a number comes first |
| [`NotText`](#nottext) | The bytes are not UTF-8 text |
| [`NotBytes`](#notbytes) | The text is not hex, or not base64 |

The examples are fragments of the program `bytes_work.lid`, each followed by what it prints. They start from:

```lidra
const word = "Tea é".bytes
const mark = Bytes.from_list([80, 75, 3, 4])
```

## Bytes

```lidra
export type Bytes native
```

A run of bytes. `text.bytes` gives the bytes of a text in UTF-8, as [Text](text.md) describes. Whole files come as bytes from [`files.read_bytes`](files.md#filesread_bytes), and random ones from [`random.bytes`](system.md#randombytes).

`bytes[place]` gives the byte at a place, the first being 0, as an `Option` of a number from 0 to 255: `None` where there is no such byte. A `for` cannot go through a `Bytes`. Go through the places instead:

```lidra
var total = 0
for at in 0 until mark.count { total += mark[at] else 0 }
terminal.print("{total}")
```

```text
162
```

```lidra
terminal.print("{word[0] else 0}")
if word[99] is None { terminal.print("no byte 99") }
if mark == Bytes.from_list([80, 75, 3, 4]) { terminal.print("equal") }
```

```text
84
no byte 99
equal
```

### Bytes.count

```lidra
fn Bytes.count -> Int
```

Gives the number of bytes. Read without parentheses. A letter outside ASCII takes more than one byte, so this is not the number of characters.

```lidra
terminal.print("{word.count}")
```

```text
6
```

### Bytes.is_empty

```lidra
fn Bytes.is_empty() -> Bool
```

Says whether there are no bytes.

```lidra
if "".bytes.is_empty() { terminal.print("empty") }
```

```text
empty
```

### Bytes.take

```lidra
fn Bytes.take(most: Int) -> Bytes
```

Gives the first `most` bytes, or all of them when there are fewer. A number below 0 gives none.

### Bytes.drop

```lidra
fn Bytes.drop(few: Int) -> Bytes
```

Gives the bytes without the first `few`, and none when there are no more than that.

### Bytes.joined

```lidra
fn Bytes.joined(other: Bytes) -> Bytes
```

Gives these bytes followed by the others.

```lidra
terminal.print(try word.take(3).to_text())
terminal.print(word.drop(4).to_hex())
terminal.print(try word.take(3).joined(" cup".bytes).to_text())
```

```text
Tea
c3a9
Tea cup
```

### Bytes.to_text

```lidra
fn Bytes.to_text() -> Text fails NotText
```

Gives the text that the bytes are in UTF-8.

Fails: `NotText` when they are not UTF-8.

```lidra
match Bytes.from_list([255, 254]).to_text() {
  text => terminal.print(text)
  NotText as problem => terminal.print(problem.message)
}
```

```text
These bytes are not text.
```

### Bytes.to_hex

```lidra
fn Bytes.to_hex() -> Text
```

Gives two hex digits for each byte, in small letters.

### Bytes.to_base64

```lidra
fn Bytes.to_base64() -> Text
```

Gives the bytes in base64, with `=` at the end where the count asks for it.

```lidra
terminal.print(word.to_hex())
terminal.print(word.to_base64())
```

```text
54656120c3a9
VGVhIMOp
```

### Bytes..from_hex

```lidra
fn Bytes..from_hex(text: Text) -> Bytes fails NotBytes
```

Gives the bytes that a text of hex digits stands for.

Fails: `NotBytes` when the text is not hex.

### Bytes..from_base64

```lidra
fn Bytes..from_base64(text: Text) -> Bytes fails NotBytes
```

Gives the bytes that a base64 text stands for.

Fails: `NotBytes` when the text is not base64.

```lidra
terminal.print((try Bytes.from_hex("504b0304")).to_base64())
terminal.print((try Bytes.from_base64("UEsDBA==")).to_hex())
```

```text
UEsDBA==
504b0304
```

```lidra
match Bytes.from_hex("xyz") {
  bytes => terminal.print(bytes.to_hex())
  NotBytes as problem => terminal.print(problem.message)
}
```

```text
This text does not stand for bytes.
```

### Bytes..from_list

```lidra
fn Bytes..from_list(list: List<Int>) -> Bytes
```

Gives the bytes with those numbers, each from 0 to 255.

It cannot fail. A number outside 0 to 255 is a bug: the program stops with a message that names the call.

```lidra
terminal.print(mark.to_hex())
```

```text
504b0304
```

```console
$ lidra run too_big.lid
too_big.lid:5:18: Bytes.from_list(numbers) is given 300, and a byte is a number from 0 to 255
  module TooBig: Show a number that is no byte.
```

### Bytes..from_number

```lidra
fn Bytes..from_number(number: Int, size: Int, order: ByteOrder) -> Bytes
```

Gives one whole number as `size` bytes, in the [byte order](#byteorder) given. A number below 0 is written in two's complement.

It cannot fail. A `size` outside 1 to 8, and a number that does not fit in that many bytes, are bugs.

```lidra
terminal.print(Bytes.from_number(number: 500, size: 4, order: Big).to_hex())
terminal.print(
  Bytes.from_number(number: 500, size: 4, order: Little).to_hex(),
)
terminal.print(Bytes.from_number(number: -2, size: 2, order: Big).to_hex())
```

```text
000001f4
f4010000
fffe
```

```console
$ lidra run no_room.lid
no_room.lid:4:18: Bytes.from_number(number: 70000 + settings.words.count, size: 2, order: Big) is given 70000, which does not fit in 2 bytes
  module NoRoom: Show a number that does not fit its bytes.
```

### Bytes.number

```lidra
fn Bytes.number(at: Int, size: Int, order: ByteOrder, signed: Bool = false) -> Option<Int>
```

Gives the whole number that the `size` bytes from place `at` stand for, in the [byte order](#byteorder) given, and `None` where there are not that many bytes from there.

Without `signed` the number is 0 or above. With `signed: true` the first bit is the sign, so the number can be below 0. A `size` outside 1 to 8 is a bug.

```lidra
const four = try Bytes.from_hex("0000fffe")
terminal.print("{four.number(at: 0, size: 4, order: Big) else -1}")
terminal.print("{four.number(at: 2, size: 2, order: Big) else -1}")
terminal.print(
  "{four.number(at: 2, size: 2, order: Big, signed: true) else -1}",
)
terminal.print("{four.number(at: 2, size: 2, order: Little) else -1}")
if four.number(at: 2, size: 4, order: Big) is None {
  terminal.print("not enough bytes")
}
```

```text
65534
65534
-2
65279
not enough bytes
```

### Bytes.sha256

```lidra
fn Bytes.sha256() -> Bytes
```

Gives the SHA-256 fingerprint of the bytes: 32 bytes that differ for any two inputs you will ever meet.

```lidra
terminal.print("abc".bytes.sha256().to_hex())
```

```text
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

### Bytes.sealed_with

```lidra
fn Bytes.sealed_with(key: Bytes) -> Bytes
```

Gives the HMAC-SHA-256 of the bytes under a key: 32 bytes that only somebody with the key can compute. It proves that a message comes from a holder of the key and was not changed. It does not hide the message.

```lidra
terminal.print("abc".bytes.sealed_with("key".bytes).to_hex())
```

```text
9c196e32dc0175f86f4b1cb89289d6619de6bee699e4c378e68309ed97a1a6ab
```

## ByteOrder

```lidra
export type ByteOrder = Big | Little
```

Says which end of a number comes first in its bytes. `Big` puts the largest part first, as network formats and PNG do. `Little` puts the smallest part first, as most processors and many file formats do. There is no default, because file formats differ and a wrong guess reads a wrong number without any error.

## Single bytes in a file

An open file remembers its place, and you can move it. These functions are described on the [Files](files.md) page:

| Write | On | Does |
| --- | --- | --- |
| `file.read(4)` | `Reader`, `Editor` | Reads the next 4 bytes, or fewer at the end of the file |
| `file.go_to(16)` | `Reader`, `Editor` | Moves to byte 16. The first byte is 0 |
| `file.place`, `file.size` | `Reader`, `Editor` | Where it is, and how long the file is |
| `file.write_bytes(bytes)` | `Writer`, `Editor` | Writes bytes, in an `Editor` over what is at that place |
| `file.cut(at: 100)` | `Editor` | Drops everything from byte 100 on |
| `file.keep()` | `Writer`, `Editor` | Waits until the disk really has it |

This reads the width of a PNG picture, which is always in bytes 16 to 19, largest part first:

```lidra
fn width(files: system.Files, name: Text) -> Option<Int>
  fails NoSuchFile, FileError
{
  try with file = files.open(name) {
    try file.go_to(16)
    const four = try file.read(4)
    four.number(at: 0, size: 4, order: Big)
  }
}
test {
  const files = system.Files.mock()
  const head = Bytes.from_hex("89504e470d0a1a0a0000000d49484452")
  files.write_bytes(
    name: "cat.png",
    bytes: head.joined(Bytes.from_number(number: 640, size: 4, order: Big)),
  )
  width(files, name: "cat.png") == Some(640)
}
```

This changes one score in a file of 4-byte numbers and leaves the rest of the file alone:

```lidra
fn set_score(files: system.Files, player: Int, score: Int)
  fails NoSuchFile, FileError
{
  try with file = files.edit("scores.bin") {
    try file.go_to(player * 4)
    const four = Bytes.from_number(number: score, size: 4, order: Little)
    try file.write_bytes(four)
  }
}
test {
  const files = system.Files.mock()
  files.write_bytes(
    name: "scores.bin",
    bytes: Bytes.from_list([1, 0, 0, 0, 2, 0, 0, 0]),
  )
  set_score(files, player: 1, score: 500)
  files.read_bytes("scores.bin").to_hex() == "01000000f4010000"
}
```

```console
$ lidra test bytes_work.lid
OK: 1 module, 4 functions, 2 tests (2 run)
```

:::warning
A power cut during `edit` can leave a change half done. `files.write_text` and `files.write_bytes` write the whole file or nothing.
:::

## Errors

### NotText

```lidra
export error NotText "These bytes are not text."
```

Given by [`to_text`](#bytesto_text) for bytes that are not UTF-8.

### NotBytes

```lidra
export error NotBytes "This text does not stand for bytes."
```

Given by [`from_hex`](#bytesfrom_hex) and [`from_base64`](#bytesfrom_base64).

```lidra
match Bytes.from_base64("not base64!") {
  bytes => terminal.print(bytes.to_hex())
  NotBytes as problem => terminal.print(problem.message)
}
```

```text
This text does not stand for bytes.
```

## See also

- [Files](files.md): reading, writing and opening files
- [Text](text.md): `text.bytes` and the other functions of text
- [Network](network.md): the `body` of a request and of an answer is `Bytes`
- [Clock, random, environment and the rest](system.md): `random.bytes` for keys
- [JSON](json.md): bytes are written in base64
