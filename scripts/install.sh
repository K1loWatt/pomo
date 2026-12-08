#!/bin/sh
# Install or update pomodoro from the latest GitHub release.
#   curl -fsSL https://raw.githubusercontent.com/K1loWatt/pomodoro/main/scripts/install.sh | sh
set -eu

REPO="K1loWatt/pomodoro"
INSTALL_DIR="${POMODORO_INSTALL_DIR:-$HOME/.local/bin}"
BIN_PATH="$INSTALL_DIR/pomodoro"

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) asset="pomodoro-linux-x86_64" ;;
    *) echo "No prebuilt binary for $(uname -s)/$(uname -m) yet (Linux x86_64 only)." >&2; exit 1 ;;
esac

url="https://github.com/$REPO/releases/latest/download/$asset"
tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT

echo "==> Downloading $url"
curl -fsSL "$url" -o "$tmp"
chmod +x "$tmp"
mkdir -p "$INSTALL_DIR"
mv "$tmp" "$BIN_PATH"
echo "==> Installed $("$BIN_PATH" --version) to $BIN_PATH"

case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *) echo "Add $INSTALL_DIR to your PATH:  export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac
