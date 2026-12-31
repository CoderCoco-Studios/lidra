#!/bin/sh
# Runs a test program, which holds its C library, in a container of another distribution:
#   release/in_container.sh <image> <program> [<word>...]
# Cargo calls it for the tests on Alpine: .github/workflows/systems.yml
# @spec LINUX-050
set -eu

image=$1
shift
exec docker run --rm --init --network host --user "$(id -u):$(id -g)" --env HOME=/tmp \
  --volume "$PWD:$PWD" --workdir "$PWD" "$image" "$@"
