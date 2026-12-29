#!/usr/bin/env sh
set -eu

REPO="${ELEPHOST_REPO:-yangzan-minstack/elephost}"
VERSION="${ELEPHOST_VERSION:-latest}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$ARCH" in
  x86_64|amd64) TARGET_ARCH="x86_64" ;;
  aarch64|arm64) TARGET_ARCH="aarch64" ;;
  *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
esac

if [ -n "${TERMUX_VERSION:-}" ] || [ -d "/data/data/com.termux" ]; then
  PLATFORM="android"
  INSTALL_DIR="${PREFIX:-/data/data/com.termux/files/usr}/bin"
  ASSET="elephost-android-${TARGET_ARCH}.tar.gz"
elif [ "$OS" = "Linux" ]; then
  PLATFORM="linux"
  INSTALL_DIR="/usr/local/bin"
  ASSET="elephost-linux-${TARGET_ARCH}.tar.gz"
elif [ "$OS" = "Darwin" ]; then
  PLATFORM="macos"
  INSTALL_DIR="/usr/local/bin"
  ASSET="elephost-macos-${TARGET_ARCH}.tar.gz"
else
  echo "Unsupported OS: $OS (use install.ps1 on Windows)" >&2
  exit 1
fi

if [ "$VERSION" = "latest" ]; then
  URL="https://github.com/${REPO}/releases/latest/download/${ASSET}"
else
  URL="https://github.com/${REPO}/releases/download/${VERSION}/${ASSET}"
fi

echo "Installing Elephost for ${PLATFORM}/${TARGET_ARCH}..."
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

curl -fsSL "$URL" -o "$TMP_DIR/$ASSET"
tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"

if [ -w "$INSTALL_DIR" ]; then
  install -m 755 "$TMP_DIR/elephost" "$INSTALL_DIR/elephost"
else
  sudo install -m 755 "$TMP_DIR/elephost" "$INSTALL_DIR/elephost"
fi

echo "✔ Elephost installed to $INSTALL_DIR/elephost"
echo "Run 'elephost init' then 'elephost start' to begin!"
