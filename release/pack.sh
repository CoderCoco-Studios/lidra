#!/bin/sh
# Makes the files of a release out of the three tools, laid out as GitHub serves them:
#   release/pack.sh <Linux tool for x64> <Linux tool for ARM64> <Windows tool> <version> <folder>
# docs/intent/systems/systems-design.md
# @spec SYS-048, SYS-049, SYS-053, LINUX-032
set -eu

x64=$1 arm64=$2 windows=$3 version=$4 to=$5
here=$(cd "$(dirname "$0")/.." && pwd)

stop() {
  printf '%s\n' "$1" >&2
  exit 1
}

for file in LICENSE LICENSE-EXCEPTION.md NOTICES.md; do
  [ -f "$here/$file" ] || stop "A release holds $file, and there is none."
done
chmod +x "$x64"
says=$("$x64" version)
[ "$says" = "lidra $version" ] || stop "The tool says that it is \"$says\", and the release would be $version."
for tool in "$x64" "$arm64"; do
  told=$(readelf -lWd "$tool")
  case $told in
    *INTERP* | *NEEDED*) stop "$tool asks for libraries of the system, and may ask for none." ;;
  esac
done

mkdir -p "$to/latest/download" "$to/download/v$version"
to=$(cd "$to" && pwd)
files=$to/download/v$version
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp "$here/LICENSE" "$here/LICENSE-EXCEPTION.md" "$here/NOTICES.md" "$work"
cp "$windows" "$work/lidra.exe"
for chip in x64 arm64; do
  if [ $chip = x64 ]; then cp "$x64" "$work/lidra"; else cp "$arm64" "$work/lidra"; fi
  chmod 755 "$work/lidra"
  tar --owner=0 --group=0 -C "$work" -czf "$files/lidra-linux-$chip.tar.gz" lidra LICENSE LICENSE-EXCEPTION.md NOTICES.md
done
(
  cd "$work"
  zip -q "$files/lidra-windows-x64.zip" lidra.exe LICENSE LICENSE-EXCEPTION.md NOTICES.md
  cd "$files"
  { echo "lidra $version"; sha256sum lidra-linux-x64.tar.gz lidra-linux-arm64.tar.gz lidra-windows-x64.zip; } > newest.txt
)
cp "$here/release/install.sh" "$here/release/install.ps1" "$files"
cp "$files"/* "$to/latest/download"
