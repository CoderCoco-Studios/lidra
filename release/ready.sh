#!/bin/sh
# Gives a bare container what fetches a file, where it has nothing for that.
# docs/intent/linux/linux-design.md
set -eu

has() { command -v "$1" >/dev/null; }

if { has curl || has wget; } && has tar && has gzip; then exit 0; fi
if has apt-get; then
  # Debian moves what is no longer kept up.
  if grep -q '^VERSION_ID="10"' /etc/os-release; then
    sed -i 's|deb.debian.org|archive.debian.org|; s|security.debian.org|archive.debian.org|; /-updates/d' /etc/apt/sources.list
  fi
  apt-get update -q
  apt-get install -qy curl ca-certificates
else
  dnf install -qy curl tar gzip --allowerasing
fi
