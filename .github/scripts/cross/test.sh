#!/usr/bin/env bash
set -euo pipefail

target=${1:?usage: test.sh <target>}
here=$(dirname "$(realpath "$0")")
root=$(realpath "$here/../../..")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

compile() {
  local arguments=(--workspace --locked --no-run --message-format json-render-diagnostics)
  case $target in
    riscv64gc-unknown-freebsd)
      export ZIG_TARGET=riscv64-freebsd.14.0 RUSTC_BOOTSTRAP=1
      export CARGO_TARGET_RISCV64GC_UNKNOWN_FREEBSD_LINKER="$here/zig-linker.sh"
      cargo test "${arguments[@]}" -Zbuild-std=std,panic_abort,test --target "$target"
      ;;
    riscv64gc-unknown-linux-gnu) cargo-zigbuild test "${arguments[@]}" --target "$target.2.27" ;;
    *) cargo-zigbuild test "${arguments[@]}" --target "$target" ;;
  esac
}

runner() {
  local processor=${target%%-*}
  processor=${processor/gc/}
  if [ "$processor" = "$(uname -m)" ]; then
    echo env
  else
    command -v "qemu-$processor-static" || command -v "qemu-$processor"
  fi
}

run_here() {
  local program folder binary
  program=$(runner)
  export QEMU_LD_PREFIX=/usr/riscv64-linux-gnu
  while IFS=$'\t' read -r folder binary; do
    (cd "$folder" && "$program" "$binary")
  done < "$work/tests"
}

run_in_freebsd() {
  local binary
  mkdir -p "$work/payload/ariane"
  while IFS=$'\t' read -r _ binary; do
    if [[ "${binary##*/}" != architecture-* ]]; then
      cp "$binary" "$work/payload/ariane/"
    fi
  done < "$work/tests"
  cp "$here/freebsd-run.sh" "$work/payload/ariane/run.sh"
  tar -c -f "$work/payload.tar" -C "$work/payload" ariane
  "$here/freebsd-image.sh" "$work/freebsd.qcow2"
  python3 "$here/freebsd_vm.py" --image "$work/freebsd.qcow2" --payload "$work/payload.tar" --script /ariane/run.sh
}

cd "$root"
compile > "$work/messages"
jq -r 'select(.reason == "compiler-artifact" and .executable != null and .profile.test)
  | "\(.manifest_path | rtrimstr("/Cargo.toml"))\t\(.executable)"' "$work/messages" > "$work/tests"
count=$(wc -l < "$work/tests")
if [ "$count" -lt 5 ]; then
  echo "ERROR: $count test programs for $target" >&2
  exit 1
fi

case $target in
  *-linux-*) run_here | tee "$work/output" ;;
  x86_64-unknown-freebsd) run_in_freebsd | tee "$work/output" ;;
  *)
    echo "COMPILED $target: $count test programs, not run, no machine for it"
    exit 0
    ;;
esac
passed=$(grep -c '^test result: ok\. [1-9]' "$work/output" || true)
if [ "$passed" -lt 2 ]; then
  echo "ERROR: $passed test programs reported a test for $target" >&2
  exit 1
fi
echo "RUN $target: $passed test programs passed"
