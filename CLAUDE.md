# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

A Bevy game project built for a **server-first workflow**: game logic, ECS systems, and non-rendering code are developed headlessly on a remote server, then the full client build (with rendering/audio) is done on a local machine with a GPU.

## Development Shells

```bash
nix develop            # Server shell — headless, no graphics deps
nix develop .#client   # Client shell — full Bevy rendering/audio deps
direnv allow           # Auto-loads the server (default) shell
```

## Build & Run Commands

```bash
# On the server (headless — no window, no GPU required)
cargo run --features server
cargo check --features server
cargo clippy --features server

# On the laptop (full rendering)
cargo run --features client
cargo build --release --features client

# Iterative development
cargo watch -x "check --features server"

# Dependency audit
cargo deny check
```

## Architecture

### Feature Flags (`Cargo.toml`)

- `server` — headless Bevy with `MinimalPlugins`: scheduler, time, ECS, transforms. No windowing, rendering, or audio.
- `client` — full `DefaultPlugins` including rendering (wgpu/Vulkan), winit, audio, input.

Game logic lives outside both feature gates so it compiles and runs identically on server and client. Rendering/UI systems are gated behind `#[cfg(feature = "client")]`.

### Plugin Pattern

Structure new systems as `Plugin` impls and add them to `main.rs` unconditionally. Only windowing/rendering plugins go in the `client` feature branch. This keeps the ECS world and all game state identical between builds.

### Nix Shells

- `default` (server): Rust toolchain, cargo tools, `mold` linker, no graphics libraries.
- `client`: Adds `vulkan-loader`, `wayland`, X11 libs, `alsa-lib`, `udev` for gamepad/input. Sets `LD_LIBRARY_PATH` for Vulkan. Use this shell when building/running the client on the laptop.

`mold` is used as the linker in both shells (`RUSTFLAGS = "-C link-arg=-fuse-ld=mold"`) for faster iteration link times.

### Dev Profile Optimizations

`Cargo.toml` sets `opt-level = 3` for all dependencies in debug builds. This dramatically speeds up Bevy debug builds at the cost of slightly slower initial compilation. Game code itself uses `opt-level = 1`.

## Bevy Version

Currently on Bevy `0.15`. Check [crates.io/crates/bevy](https://crates.io/crates/bevy) for newer releases before starting a new project.
