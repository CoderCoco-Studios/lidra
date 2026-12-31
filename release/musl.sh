#!/bin/sh
# Makes what static programs are linked with: musl, and mimalloc for their memory.
#   LIDRA_LLVM=<LLVM's release> release/musl.sh <folder>
# A tool that is then built as release holds them: docs/intent/linux/linux-design.md
# @spec LINUX-010
set -eu

here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
to=$(cd "$1" && pwd)
chip=$(uname -m)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
PATH=$LIDRA_LLVM/bin:$PATH

get() {
  curl -sSfL --retry 3 -o "$work/$1.tar.gz" "$2"
  echo "$3  $work/$1.tar.gz" | sha256sum -c >&2
  mkdir "$work/$1"
  tar -xzf "$work/$1.tar.gz" -C "$work/$1" --strip-components=1
}
get musl http://archive.ubuntu.com/ubuntu/pool/universe/m/musl/musl_1.2.5.orig.tar.gz a9a118bbe84d8764da0ea0d28b3ab3fae8477fc7e4085d90102b8596fc7c75e4
get mimalloc https://github.com/microsoft/mimalloc/archive/refs/tags/v2.2.4.tar.gz 754a98de5e2912fddbeaf24830f982b4540992f1bab4a0a8796ee118e0752bda

# Nothing that only newer chips have, and no call to a compiler's own library for it.
own="--target=$chip-linux-musl -w"
[ "$chip" != aarch64 ] || own="$own -mno-outline-atomics"
builtins=$(ls "$LIDRA_LLVM"/lib/clang/*/lib/"$chip"-unknown-linux-gnu/libclang_rt.builtins.a)
(
  cd "$work/musl"
  # Any `ar` makes a library of machine code.
  CC="clang $own" LIBCC="$builtins" AR=ar RANLIB=ranlib CFLAGS="-O2 -fPIC -ffunction-sections -fdata-sections" ./configure --target="$chip-linux-musl" --prefix="$to" --syslibdir="$to/lib" --disable-shared >/dev/null
  make -s -j"$(getconf _NPROCESSORS_ONLN)" install >/dev/null
)
# The kernel's own headers, which name what a terminal and other devices take.
for part in linux asm asm-generic; do
  from=/usr/include/$part
  [ -d "$from" ] || from=/usr/include/$chip-linux-gnu/$part
  cp -rL "$from" "$to/include/"
done
# mimalloc asks the system for 4 MB at a time and not for 32, so that a program also runs where little is allowed.
# shellcheck disable=SC2086
clang $own -nostdlibinc -isystem "$to/include" -O3 -DNDEBUG -DMI_LIBC_MUSL=1 -DMI_SKIP_COLLECT_ON_EXIT=1 -DMI_SEGMENT_SHIFT=22 -fPIC -ftls-model=local-dynamic -ffunction-sections -fdata-sections \
  -I"$work/mimalloc/include" -I"$work/mimalloc" -c "$here/musl/memory.c" -o "$to/lib/memory.o"
cp "$builtins" "$to/lib/builtins.a"
