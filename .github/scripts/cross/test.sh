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
  elif ! command -v "qemu-$processor-static" && ! command -v "qemu-$processor"; then
    echo "ERROR: no emulator for $processor" >&2
    return 1
  fi
}

run_here() {
  local program folder binary
  program=$(runner)
  export QEMU_LD_PREFIX=/usr/riscv64-linux-gnu
  while IFS=$'\t' read -r folder binary; do
    (cd "$folder" && "$program" "$binary" < /dev/null)
  done < "$work/tests"
}

run_in_freebsd() {
  local binary
  mkdir -p "$work/payload/ariane"
  while IFS=$'\t' read -r _ binary; do
    if [[ "${binary##*/}" = architecture-* ]]; then
      echo "LEFT OUT ${binary##*/}: it calls cargo, which the machine does not have"
    else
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
suites=$(git ls-files 'crates/*/tests/*.rs' | wc -l)

case $target in
  *-linux-*) run_here | tee "$work/output" ;;
  x86_64-unknown-freebsd)
    run_in_freebsd | tee "$work/output"
    left_out=$(grep -c '^LEFT OUT ' "$work/output")
    count=$((count - left_out))
    suites=$((suites - left_out))
    ;;
  aarch64-unknown-freebsd | riscv64gc-unknown-freebsd)
    echo "COMPILED ONLY $target: $count test programs, none was run, no emulated machine is set up here"
    exit 0
    ;;
  *)
    echo "ERROR: nothing says how to run $target" >&2
    exit 1
    ;;
esac
finished=$(grep -c '^test result: ok\. .* 0 ignored;' "$work/output" || true)
filled=$(grep -c '^test result: ok\. [1-9]' "$work/output" || true)
if [ "$suites" -eq 0 ] || [ "$finished" -ne "$count" ] || [ "$filled" -lt "$suites" ]; then
  echo "ERROR: $target finished $finished programs of $count, $filled with a test for $suites suites" >&2
  exit 1
fi
echo "RUN $target: $finished test programs, $filled with a test"
