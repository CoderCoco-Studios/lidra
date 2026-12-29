#!/bin/sh
# Puts Lidra in ~/.local/bin, or in the folder that LIDRA_TO names. It needs no administrator.
# docs/intent/systems/systems-design.md
# @spec SYS-040, SYS-046, SYS-047
set -eu

stop() {
  printf '%s\n' "$1" >&2
  exit 1
}

# All of it is read before any of it runs, in case the connection ends half way.
install_lidra() {
  from=${LIDRA_FROM:-https://github.com/CoderCoco-Studios/lidra/releases}
  from=${from%/}
  to=${LIDRA_TO:-$HOME/.local/bin}
  case "$(uname -s) $(uname -m)" in
    "Linux x86_64") file=lidra-linux-x64.tar.gz ;;
    *) stop "There is no download of Lidra for $(uname -s) on $(uname -m) yet. It runs on Linux and Windows, on x64." ;;
  esac
  for tool in curl tar gzip sha256sum; do
    command -v "$tool" >/dev/null || stop "Installing Lidra needs $tool. Install it, and try again."
  done
  case $from in
    http://127.0.0.1:* | http://localhost:*) ways='=http,https' ;;
    *) ways='=https' ;;
  esac
  fetch() {
    curl -fsSL --proto "$ways" --proto-redir "$ways" --retry 3 -o "$2" -- "$1" || stop "Lidra could not be fetched from $1."
  }

  mkdir -p "$to"
  beside=$(mktemp -d "$to/.lidra-install-XXXXXX")
  trap 'rm -rf "$beside"' EXIT
  trap 'exit 1' HUP INT TERM
  fetch "$from/latest/download/newest.txt" "$beside/newest.txt"
  version=$(sed -n '1s/^lidra \([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)$/\1/p' "$beside/newest.txt")
  [ -n "$version" ] || stop "$from holds no release of Lidra."
  known=$(sed -n "s/^\([0-9a-f]\{64\}\)  $file\$/\1/p" "$beside/newest.txt")
  [ -n "$known" ] || stop "Lidra $version has no download for this system."
  echo "Fetching Lidra $version"
  fetch "$from/download/v$version/$file" "$beside/$file"
  print=$(sha256sum <"$beside/$file")
  [ "${print%% *}" = "$known" ] || stop "What came is not Lidra $version: its fingerprint differs. Nothing was installed."
  tar -xzf "$beside/$file" -C "$beside" lidra
  "$beside/lidra" version >/dev/null || stop "Lidra $version does not start on this machine. It needs glibc 2.34 or newer. Nothing was installed."
  mv -f "$beside/lidra" "$to/lidra"

  echo "Lidra $version is in $to."
  case ":$PATH:" in
    *":$to:"*) echo "Try it: lidra guide" ;;
    *)
      echo "Your shell does not look there yet. Add this line to your shell's profile, such as ~/.profile, and open a new terminal:"
      echo "  export PATH=\"$to:\$PATH\""
      ;;
  esac
}

install_lidra
