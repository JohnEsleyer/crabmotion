#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: 'cargo' not found. Please install the Rust toolchain from https://rustup.rs" >&2
    exit 1
fi

if ! command -v ffmpeg >/dev/null 2>&1; then
    echo "Warning: 'ffmpeg' not found in PATH. Video clip decoding and MP4 export require ffmpeg." >&2
fi

echo "Building crabmotion (release)..."
cargo build --release --manifest-path "${ROOT_DIR}/Cargo.toml" --bin crabmotion

BIN_PATH="${ROOT_DIR}/target/release/crabmotion"
if [ ! -f "${BIN_PATH}" ]; then
    echo "Error: Expected binary not found at ${BIN_PATH}" >&2
    exit 1
fi

install_binary() {
    local dest_dir="$1"
    if [ -w "${dest_dir}" ]; then
        install -m 755 "${BIN_PATH}" "${dest_dir}/crabmotion"
    elif command -v sudo >/dev/null 2>&1; then
        sudo install -m 755 "${BIN_PATH}" "${dest_dir}/crabmotion"
    else
        return 1
    fi
}

if [ ! -d "${INSTALL_DIR}" ]; then
    mkdir -p "${INSTALL_DIR}" 2>/dev/null || true
fi

if install_binary "${INSTALL_DIR}"; then
    FINAL_DIR="${INSTALL_DIR}"
else
    FINAL_DIR="${HOME}/.local/bin"
    mkdir -p "${FINAL_DIR}"
    install -m 755 "${BIN_PATH}" "${FINAL_DIR}/crabmotion"
    echo "Note: Installed to ${FINAL_DIR} because ${INSTALL_DIR} was not writable."
fi

echo "Installed crabmotion to ${FINAL_DIR}/crabmotion"
if ! command -v crabmotion >/dev/null 2>&1; then
    echo "Ensure ${FINAL_DIR} is in your PATH, e.g.:"
    echo "  export PATH=\"${FINAL_DIR}:\$PATH\""
fi
echo "Try: crabmotion render examples/single-clip/project.motion"
