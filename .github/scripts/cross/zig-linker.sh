#!/bin/sh
set -eu

for argument; do
  shift
  case $argument in
    --target=* | -lkvm | -lmemstat | -lprocstat | -ldevstat) ;;
    *) set -- "$@" "$argument" ;;
  esac
done
exec python3 -m ziglang cc -target "${ZIG_TARGET:?}" "$@"
