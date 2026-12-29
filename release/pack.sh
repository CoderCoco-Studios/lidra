#!/bin/sh
# Makes the files of a release out of the two tools, laid out as GitHub serves them:
#   release/pack.sh <Linux tool> <Windows tool> <version> <folder>
# docs/intent/systems/systems-design.md
# @spec SYS-048, SYS-049, SYS-053
set -eu

linux=$1 windows=$2 version=$3 to=$4
here=$(cd "$(dirname "$0")/.." && pwd)

stop() {
  printf '%s\n' "$1" >&2
  exit 1
}

for file in LICENSE LICENSE-EXCEPTION.md NOTICES.md; do
  [ -f "$here/$file" ] || stop "A release holds $file, and there is none."
done
chmod +x "$linux"
says=$("$linux" version)
[ "$says" = "lidra $version" ] || stop "The tool says that it is \"$says\", and the release would be $version."
needs=$(objdump -T "$linux" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -Vu | tail -1)
[ "$(printf '%s\n2.34\n' "$needs" | sort -V | tail -1)" = 2.34 ] || stop "The tool needs glibc $needs, and may need 2.34 at most."

mkdir -p "$to/latest/download" "$to/download/v$version"
to=$(cd "$to" && pwd)
files=$to/download/v$version
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp "$here/LICENSE" "$here/LICENSE-EXCEPTION.md" "$here/NOTICES.md" "$work"
cp "$linux" "$work/lidra"
cp "$windows" "$work/lidra.exe"
chmod 755 "$work/lidra"
(
  cd "$work"
  tar --owner=0 --group=0 -czf "$files/lidra-linux-x64.tar.gz" lidra LICENSE LICENSE-EXCEPTION.md NOTICES.md
  zip -q "$files/lidra-windows-x64.zip" lidra.exe LICENSE LICENSE-EXCEPTION.md NOTICES.md
  cd "$files"
  { echo "lidra $version"; sha256sum lidra-linux-x64.tar.gz lidra-windows-x64.zip; } > newest.txt
)
cp "$here/release/install.sh" "$here/release/install.ps1" "$files"
cp "$files"/* "$to/latest/download"
