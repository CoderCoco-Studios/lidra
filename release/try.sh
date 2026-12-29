#!/bin/sh
# Installs Lidra on a machine that has no Clang, and uses it there:
#   release/try.sh <address of the release> <folder of the samples>
# docs/intent/systems/systems-design.md
# @spec SYS-048, SYS-054
set -eu

if command -v clang gcc cc; then
  echo "This machine has a C compiler, so it shows nothing." >&2
  exit 1
fi
export LIDRA_FROM="$1" SHELL=/bin/bash
curl -fsSL "$LIDRA_FROM/latest/download/install.sh" | sh
bash -ic 'lidra version'
PATH="$HOME/.local/bin:$PATH"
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
lidra upgrade
