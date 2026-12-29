#!/usr/bin/env bash
set -euo pipefail

target=${1:?usage: install.sh <target> <folder>}
folder=${2:?usage: install.sh <target> <folder>}
here=$(dirname "$(realpath "$0")")

rustup toolchain install
case $target in
  riscv64gc-unknown-freebsd) rustup component add rust-src ;;
  *) rustup target add "$target" ;;
esac
python3 -m venv "$folder"
"$folder/bin/pip" install --quiet --require-hashes --requirement "$here/ziglang.txt"
cargo install --quiet --locked --version 0.24.0 --root "$folder" cargo-zigbuild

packages=()
case $target in
  riscv64gc-unknown-linux-*) packages=(qemu-user-static libc6-riscv64-cross) ;;
  x86_64-unknown-freebsd) packages=(qemu-system-x86) ;;
esac
if [ "${#packages[@]}" -gt 0 ]; then
  sudo apt-get update -qq
  sudo apt-get install -y -qq --no-install-recommends "${packages[@]}"
fi
if [ "$target" = x86_64-unknown-freebsd ]; then
  sudo chmod 0666 /dev/kvm
fi
