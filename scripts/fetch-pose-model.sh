#!/usr/bin/env bash
# Download RTMPose-M (256x192, SimCC) ONNX and verify its pinned SHA-256.
# Source: AXERA-TECH/RTMPose on Hugging Face (Apache-2.0), derived from OpenMMLab MMPose.
set -euo pipefail

URL="https://huggingface.co/AXERA-TECH/RTMPose/resolve/726c3acf17cff3a13958bc30da0aa6bf125312b1/rtmpose_m_256x192_no_hs.onnx"
SHA256="87bd9ae001505183d5489065663728728ed6b0a576a11785dcc4efefbe5d4796"

root="$(cd "$(dirname "$0")/.." && pwd)"
dest="$root/models/rtmpose-m-256x192.onnx"
mkdir -p "$(dirname "$dest")"

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

if [ -f "$dest" ] && [ "$(sha256_of "$dest")" = "$SHA256" ]; then
  echo "ok: $dest already present and verified"
  exit 0
fi

tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT
curl -fsSL -o "$tmp" "$URL"
if [ "$(sha256_of "$tmp")" != "$SHA256" ]; then
  echo "sha256 mismatch for $URL" >&2
  exit 1
fi
mv "$tmp" "$dest"
trap - EXIT
echo "ok: $dest"
