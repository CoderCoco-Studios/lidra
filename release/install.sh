#!/bin/sh
# Puts Lidra in ~/.local/bin, or in the folder that LIDRA_TO names. It needs no administrator.
# docs/intent/systems/systems-design.md
# @spec SYS-040, SYS-046, SYS-047, SYS-054, SYS-055, LINUX-030, LINUX-031, LINUX-033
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
    "Linux aarch64" | "Linux arm64") file=lidra-linux-arm64.tar.gz ;;
    *) stop "There is no download of Lidra for $(uname -s) on $(uname -m) yet. It runs on Linux on x64 and ARM64, and on Windows on x64." ;;
  esac
  # A 32-bit system on such a chip cannot start it.
  [ "$(getconf LONG_BIT 2>/dev/null || echo 64)" = 64 ] || stop "This is a 32-bit system, and Lidra needs one of 64 bits."
  # A small system may have only wget. BusyBox's own asks for no certificate, but Alpine has
  # that done by another program, which does.
  with=curl
  if ! command -v curl >/dev/null && command -v wget >/dev/null; then
    if [ -f /etc/alpine-release ] || wget --version 2>/dev/null | grep -q "GNU Wget"; then with=wget; fi
  fi
  for tool in $with tar gzip sha256sum; do
    command -v "$tool" >/dev/null || stop "Installing Lidra needs $tool. Install it, and try again."
  done
  case $from in
    http://127.0.0.1:* | http://localhost:*) ways='=http,https' safe='https://|http://127\.0\.0\.1:|http://localhost:' ;;
    *) ways='=https' safe='https://' ;;
  esac
  fetch() {
    if [ $with = wget ]; then
      printf '%s\n' "$1" | grep -qE "^($safe)" || stop "Lidra could not be fetched from $1, which is no https address."
      wget -S -O "$2" "$1" 2>"$beside/said" || stop "Lidra could not be fetched from $1."
      # It goes wherever an answer sends it, so its way is looked at before anything uses what came.
      if grep -q "validation not implemented" "$beside/said"; then stop "The wget of this machine does not check who answers. Install curl, and try again."; fi
      if sed -n 's/^ *[Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]: *//p' "$beside/said" | grep -E '^([A-Za-z][A-Za-z0-9+.-]*:|//)' | grep -qvE "^($safe)"; then stop "$1 sends on to an address that is not safe. Nothing was installed."; fi
      return
    fi
    curl -fsSL --proto "$ways" --proto-redir "$ways" --retry 3 -o "$2" -- "$1" || stop "Lidra could not be fetched from $1."
  }

  mkdir -p "$to"
  to=$(cd "$to" && pwd)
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
  "$beside/lidra" version >/dev/null || stop "Lidra $version does not start on this machine. Nothing was installed."
  mv -f "$beside/lidra" "$to/lidra"

  echo "Lidra $version is in $to."
  case ":$PATH:" in
    *":$to:"*) echo "Try it: lidra guide" ;;
    *) tell_the_shell ;;
  esac
}

# Has new terminals look in $to, through one line in the file that the person's shell reads.
tell_the_shell() {
  line="case \":\$PATH:\" in *\":$to:\"*) ;; *) export PATH=\"$to:\$PATH\" ;; esac"
  plain="export PATH=\"$to:\$PATH\""
  case ${SHELL##*/} in
    bash) file=$HOME/.bashrc ;;
    zsh) file=${ZDOTDIR:-$HOME}/.zshrc ;;
    fish)
      file=${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/lidra.fish
      line="contains -- \"$to\" \$PATH; or set -gx PATH \"$to\" \$PATH"
      plain="set -gx PATH \"$to\" \$PATH"
      ;;
    *) file=$HOME/.profile ;;
  esac
  # A shell would read more than a name in these.
  case $to in
    *[\"\$\`\\:]*) told= ;;
    *) told=$(add "$file" "$line" 2>/dev/null && echo yes) || told= ;;
  esac
  if [ -n "$told" ]; then
    echo "$file now tells new terminals where that is."
    echo "Open a new terminal, and try it: lidra guide"
    echo "For this terminal: $plain"
  else
    echo "Your shell does not look there yet, and $file could not be changed. Please add this line to it, and open a new terminal:"
    echo "  $plain"
  fi
}

add() {
  if [ -f "$1" ] && grep -Fqx -- "$2" "$1"; then return 0; fi
  mkdir -p "$(dirname "$1")" || return 1
  # The person's last line may have no end.
  before=
  if [ -s "$1" ] && [ -n "$(tail -c 1 "$1")" ]; then before='
'; fi
  printf '%s\n%s\n%s\n' "$before" "# Lidra: where the lidra tool is." "$2" >>"$1"
}

install_lidra
