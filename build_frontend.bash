#!/usr/bin/env bash
set -e
if [[ $1 == "--release" || $1 == "release" ]]; then
    cargo build -p status-server-frontend-implementation --target wasm32-unknown-unknown --release
    wasm-bindgen --target web --out-dir components/frontend/static/wasm --out-name frontend --no-typescript --remove-name-section --remove-producers-section target/wasm32-unknown-unknown/release/status_server_frontend_implementation.wasm
else
    cargo build -p status-server-frontend-implementation --target wasm32-unknown-unknown
    wasm-bindgen --target web --no-typescript --out-dir components/frontend/static/wasm --out-name frontend target/wasm32-unknown-unknown/debug/status_server_frontend_implementation.wasm
fi