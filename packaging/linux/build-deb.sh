#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $0 <version> <binary-path> <output-dir>" >&2
  exit 1
fi

VERSION="$1"
BINARY_PATH="$2"
OUTPUT_DIR="$3"
ARCH="amd64"
PKG_ROOT="$(mktemp -d)"

trap 'rm -rf "$PKG_ROOT"' EXIT

mkdir -p \
  "$PKG_ROOT/DEBIAN" \
  "$PKG_ROOT/usr/bin" \
  "$PKG_ROOT/usr/share/doc/mofo/examples" \
  "$PKG_ROOT/usr/share/pixmaps"

install -m 0755 "$BINARY_PATH" "$PKG_ROOT/usr/bin/mofo"
cp README.md "$PKG_ROOT/usr/share/doc/mofo/README.md"
cp examples/*.mofo "$PKG_ROOT/usr/share/doc/mofo/examples/"
install -m 0644 assets/logo.png "$PKG_ROOT/usr/share/pixmaps/mofo.png"

cat > "$PKG_ROOT/DEBIAN/control" <<EOF
Package: mofo
Version: ${VERSION}
Section: devel
Priority: optional
Architecture: ${ARCH}
Maintainer: MohmdFo <https://github.com/MohmdFo/Mofo-Language>
Description: Static-typed, interpreted programming language inspired by Python
 Mofo Language offers Python-like syntax with static typing and built-in printf.
EOF

mkdir -p "$OUTPUT_DIR"
dpkg-deb --build --root-owner-group "$PKG_ROOT" "${OUTPUT_DIR}/mofo_${VERSION}_${ARCH}.deb"
