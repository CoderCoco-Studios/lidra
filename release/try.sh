#!/bin/sh
# Installs Lidra on a machine that has no Clang, and uses it there:
#   release/try.sh <address of the release> <folder of the samples> [<folder of programs built elsewhere>]
# docs/intent/systems/systems-design.md
# @spec SYS-048, SYS-054, LINUX-011, LINUX-021, LINUX-051
set -eu

if command -v clang gcc cc; then
  echo "This machine has a C compiler, so it shows nothing." >&2
  exit 1
fi
fetch() {
  if command -v curl >/dev/null; then curl -fsSL "$1"; else wget -q -O - "$1"; fi
}
export LIDRA_FROM="$1"
newest=$(fetch "$LIDRA_FROM/latest/download/newest.txt" | head -1)
if command -v bash >/dev/null; then
  export SHELL=/bin/bash
  fetch "$LIDRA_FROM/latest/download/install.sh" | sh
  [ "$(bash -ic 'lidra version' 2>/dev/null)" = "$newest" ]
else
  export SHELL=/bin/sh
  fetch "$LIDRA_FROM/latest/download/install.sh" | sh
  [ "$(sh -lc 'lidra version')" = "$newest" ]
fi
PATH="$HOME/.local/bin:$PATH"
elsewhere=${3:+$(cd "$3" && pwd)}
cp -r "$2" /tmp/samples
cd /tmp/samples
lidra version
lidra run hello.lid
[ "$(lidra run sums.lid '2 + 3 * (4 - 1)' | tail -1)" = 11 ]
lidra test calculator.lid
lidra build hello.lid
./hello
lidra build hello.lid --wasm
lidra build calculator_screen.lid --page
lidra draw calculator_screen.lid
# One that loads a library of the system. This machine may not have that library, and then the
# program says so itself, which shows that it starts.
lidra build links.lid
echo "http://127.0.0.1:1/" >addresses.txt
./links addresses.txt >said.txt 2>&1 || true
grep -qE "reaches the network through libcurl|1 addresses did not answer" said.txt || {
  cat said.txt
  exit 1
}
# What was built on another Linux, where there is something.
if [ -n "$elsewhere" ]; then
  "$elsewhere/hello"
  [ "$("$elsewhere/sums" '2 + 3 * (4 - 1)' | tail -1)" = 11 ]
fi
lidra upgrade
