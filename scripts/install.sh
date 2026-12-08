#!/bin/sh
set -eu

REPO="MohmdFo/Mofo-Language"
VERSION="${MOFO_VERSION:-}"
INSTALL_DIR="${MOFO_INSTALL_DIR:-}"

say() {
  printf '%s\n' "$*"
}

err() {
  printf 'Error: %s\n' "$*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || err "Required command '$1' is not installed."
}

detect_target() {
  os="$(uname -s)"
  arch="$(uname -m)"

  case "$os" in
    Linux)  os_part="unknown-linux-gnu" ;;
    Darwin) os_part="apple-darwin" ;;
    *)      err "Unsupported operating system: $os" ;;
  esac

  case "$arch" in
    x86_64|amd64)   arch_part="x86_64" ;;
    arm64|aarch64)  arch_part="aarch64" ;;
    *)              err "Unsupported architecture: $arch" ;;
  esac

  if [ "$os" = "Linux" ] && [ "$arch_part" = "aarch64" ]; then
    err "Pre-built Linux aarch64 binaries are not published yet. Install via 'cargo install --git https://github.com/${REPO}'."
  fi

  printf '%s-%s' "$arch_part" "$os_part"
}

resolve_latest_tag() {
  api_url="https://api.github.com/repos/${REPO}/releases/latest"
  tag="$(curl -fsSL "$api_url" | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
  [ -n "$tag" ] || err "Could not determine latest release tag from GitHub. Set MOFO_VERSION (e.g. 0.1.0) explicitly."
  printf '%s' "$tag"
}

verify_checksum() {
  archive_path="$1"
  archive_name="$2"
  checksums_path="$3"

  expected="$(awk -v name="$archive_name" '$2 == name { print $1; exit }' "$checksums_path")"
  if [ -z "$expected" ]; then
    say "Warning: No checksum entry found for ${archive_name}; skipping verification."
    return 0
  fi

  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$archive_path" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$archive_path" | awk '{print $1}')"
  else
    say "Warning: Neither sha256sum nor shasum found; skipping checksum verification."
    return 0
  fi

  [ "$actual" = "$expected" ] || err "Checksum mismatch for ${archive_name} (expected ${expected}, got ${actual})."
}

main() {
  need_cmd curl
  need_cmd tar

  target="$(detect_target)"

  if [ -z "$VERSION" ]; then
    tag="$(resolve_latest_tag)"
    version="${tag#v}"
  else
    version="${VERSION#v}"
    tag="v${version}"
  fi

  if [ -z "$INSTALL_DIR" ]; then
    if [ -w "/usr/local/bin" ]; then
      INSTALL_DIR="/usr/local/bin"
    else
      INSTALL_DIR="${HOME}/.local/bin"
    fi
  fi

  archive_name="mofo-${version}-${target}.tar.gz"
  base_url="https://github.com/${REPO}/releases/download/${tag}"

  tmp_dir="$(mktemp -d)"
  trap 'rm -rf "$tmp_dir"' EXIT

  say "Downloading Mofo Language ${tag} (${target})..."
  curl -fsSL "${base_url}/${archive_name}" -o "${tmp_dir}/${archive_name}"

  if curl -fsSL "${base_url}/checksums.txt" -o "${tmp_dir}/checksums.txt" 2>/dev/null; then
    verify_checksum "${tmp_dir}/${archive_name}" "$archive_name" "${tmp_dir}/checksums.txt"
  fi

  mkdir -p "$INSTALL_DIR" "${tmp_dir}/extract"
  tar -xzf "${tmp_dir}/${archive_name}" -C "${tmp_dir}/extract"
  install -m 0755 "${tmp_dir}/extract/mofo" "${INSTALL_DIR}/mofo"

  say "Installed mofo to ${INSTALL_DIR}/mofo"
  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *)
      say "Note: Add ${INSTALL_DIR} to your PATH:"
      say "  export PATH=\"${INSTALL_DIR}:\$PATH\""
      ;;
  esac
}

main "$@"
