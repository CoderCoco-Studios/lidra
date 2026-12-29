#!/bin/sh
# The version of a release:
#   release/version.sh next <auto|major|minor|patch>   prints the next one, such as 0.2.0
#   release/version.sh set <version>                   writes it where the tool reads its own
# docs/intent/systems/systems-design.md
# @spec SYS-056, SYS-057
set -eu
cd "$(dirname "$0")/.."

stop() {
  printf '%s\n' "$1" >&2
  exit 1
}

next() {
  newest=$(git tag --list 'v[0-9]*' --sort=-v:refname | head -1)
  own=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
  # The first release is what the tool says already.
  if [ -z "$newest" ]; then
    echo "$own"
    return
  fi
  case $1 in
    auto) next=$(npx --yes git-cliff@2.14.2 --config cliff.toml --bumped-version) ;;
    major | minor | patch) next=$(npx --yes git-cliff@2.14.2 --config cliff.toml --bumped-version --bump "$1") ;;
    *) stop "A version is raised by auto, major, minor or patch, and not by \"$1\"." ;;
  esac
  [ "$next" != "$newest" ] || stop "Nothing has changed since $newest that a release would bring."
  echo "${next#v}"
}

put() {
  printf '%s\n' "$1" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+' || stop "\"$1\" is no version, such as 0.2.0."
  for file in Cargo.toml Cargo.lock; do
    # In both files it is the line after the name.
    sed "/^name = \"lidra\"\$/{n;s/^version = \".*\"\$/version = \"$1\"/;}" "$file" >"$file.new"
    cat "$file.new" >"$file"
    rm "$file.new"
    grep -A1 '^name = "lidra"$' "$file" | grep -qx "version = \"$1\"" || stop "$file does not hold Lidra's version after its name."
  done
}

case ${1:-} in
  next) next "${2:-auto}" ;;
  set) put "${2:-}" ;;
  *) stop "Usage: release/version.sh next <auto|major|minor|patch> | set <version>" ;;
esac
