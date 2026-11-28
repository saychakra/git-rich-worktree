#!/bin/sh
set -eu

REPO="saychakra/git-rich-worktree"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) TARGET="aarch64-apple-darwin" ;;
      x86_64)        TARGET="x86_64-apple-darwin" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64|amd64)  TARGET="x86_64-unknown-linux-musl" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS" >&2
    exit 1
    ;;
esac

URL="https://github.com/$REPO/releases/latest/download/wt-$TARGET.tar.gz"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading wt ($TARGET)..."
curl -fsSL "$URL" -o "$TMP_DIR/wt.tar.gz"

mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP_DIR/wt.tar.gz" -C "$TMP_DIR"
install -m 755 "$TMP_DIR/wt" "$INSTALL_DIR/wt"

echo "Installed wt to $INSTALL_DIR/wt"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Note: add $INSTALL_DIR to your PATH (e.g. export PATH=\"$INSTALL_DIR:\$PATH\")" ;;
esac
