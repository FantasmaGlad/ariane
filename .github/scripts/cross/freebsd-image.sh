#!/usr/bin/env bash
set -euo pipefail

readonly ADDRESS=https://download.freebsd.org/releases/VM-IMAGES/15.1-RELEASE/amd64/Latest/FreeBSD-15.1-RELEASE-amd64-ufs.qcow2.xz
readonly DIGEST=25ad16e9d0c037f40a43c6f3c474b5c1ba62eaf9204dbd7f034fdbffe2c3dae5
image=${1:?usage: freebsd-image.sh <image to write>}

curl --fail --silent --show-error --location --proto '=https' --retry 3 --speed-limit 1048576 --speed-time 60 "$ADDRESS" -o "$image.xz"
printf '%s  %s\n' "$DIGEST" "$image.xz" | sha256sum --check -
xz --decompress --force "$image.xz"
