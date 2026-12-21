#!/bin/sh
set -eu

REPO="Naveen77qwerty/Terminal-Arcade"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT HUP INT TERM

command -v cargo >/dev/null 2>&1 || {
    echo "error: Rust and Cargo are required to build Terminal Arcade." >&2
    echo "Install Rust from https://rustup.rs/ and run this script again." >&2
    exit 1
}

if [ -n "${TERMINAL_ARCADE_REPO:-}" ]; then
    SOURCE_DIR="$TERMINAL_ARCADE_REPO"
else
    command -v git >/dev/null 2>&1 || {
        echo "error: git is required to download Terminal Arcade." >&2
        exit 1
    }
    git clone --depth 1 "https://github.com/$REPO.git" "$TMP_DIR/source" >&2
    SOURCE_DIR="$TMP_DIR/source"
fi

cargo install --locked --path "$SOURCE_DIR" --root "$TMP_DIR/install"
mkdir -p "$INSTALL_DIR"
install -m 755 "$TMP_DIR/install/bin/terminal-arcade" "$INSTALL_DIR/terminal-arcade"

echo "Installed terminal-arcade to $INSTALL_DIR/terminal-arcade"
case ":$PATH:" in
    *":$INSTALL_DIR:"*) echo "Run it with: terminal-arcade" ;;
    *) echo "Add $INSTALL_DIR to PATH to run it by name." ;;
esac
