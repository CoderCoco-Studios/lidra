#!/bin/sh
# Prints the text of a release: the summary, and the whole changelog folded away under it.
#   release/notes.sh <changelog> <summary, which may be missing>
# docs/intent/systems/systems-design.md
# @spec SYS-058
set -eu
if [ -s "$2" ]; then cat "$2"; else echo "What changed is listed below."; fi
printf '\n<details>\n<summary>Every change</summary>\n\n'
cat "$1"
printf '\n</details>\n'
