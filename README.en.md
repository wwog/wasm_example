English | [中文](README.md)

## Overview
Minimal template for fast Rust → WebAssembly development:
- Depends only on Rust, wasm-bindgen, and a small script
- Default Produces both Web and Node builds，modify xtask to custom build
- Includes a minimal Vite + TS example
- Publish (publish command) is not supported for now

## Requirements
- Rust (stable)
- Target: `wasm32-unknown-unknown`
- `wasm-bindgen-cli`
- Node.js and pnpm

Install:
```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
```

## Build
```bash
cargo run -p xtask
# or
pnpm build
```
Artifacts:
- `pkg/web` for browsers
- `pkg/nodejs` for Node.js

## Run Example (Vite)
```bash
cd examples/vite
pnpm i
pnpm dev
```
Click the button in the page to call the exported Rust `greet` (uses browser `alert`).

## Structure
```
wasm/
├─ wasm_crate/   # Rust crate exporting wasm
├─ pkg/          # Build outputs (web, nodejs)
├─ xtask/        # Build task
├─ scripts/      # Node wrapper script
└─ examples/     # Vite example
```

## Notes
- Publish is not supported yet.

## License
ISC


