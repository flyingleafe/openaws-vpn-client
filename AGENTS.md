# AGENTS.md

## Project Overview

**openaws-vpn-client** is an unofficial open-source AWS VPN client for Linux, written in Rust. It implements SAML-based authentication for AWS Client VPN by spawning a local HTTP server to capture SAML credentials, then launching a patched `openvpn` binary.

Two binaries are provided:
- **openaws-vpn-client** — GTK3 GUI (requires `gui` feature)
- **openaws-vpn-cli** — CLI-only, no GTK dependency

- Rust toolchain: **1.76.0** (see `rust-toolchain.toml`)
- GUI: GTK3 via the `gtk` crate (optional)
- Async runtime: Tokio
- HTTP server: Warp

## Repository Layout

```
src/
  lib.rs             - Shared library crate (GUI-agnostic modules)
  logger.rs          - Logger trait + StdoutLogger (in lib)
  cmd.rs             - Subprocess/command execution: openvpn, pkexec (in lib)
  config.rs          - .ovpn config parsing (in lib)
  dns.rs             - DNS resolution helpers (in lib)
  local_config.rs    - Local app configuration persistence (in lib)
  saml_server.rs     - SAML HTTP receiver (in lib)
  task.rs            - Background task utilities (in lib)
  storage.rs         - File storage helpers (in lib)
  bin/
    cli.rs           - CLI binary entry point
  main.rs            - GUI binary entry point
  app.rs             - Main GTK application and UI logic (GUI only)
  gui_saml_server.rs - GUI SAML server (wraps lib saml_server, GUI only)
  manager.rs         - VPN connection manager (GUI only)
  state_manager.rs   - Application state (GUI only)
  handlers.rs        - File chooser handler (GUI only)
  log.rs             - GTK logging (implements Logger trait, GUI only)
  consts.rs          - GUI constants (GUI only)
share/               - Bundled assets (patched openvpn binary must be placed here)
scripts/             - Helper scripts (patch-openvpn.sh)
musl/                - Experimental musl/Docker build
```

## Build

### GUI binary (default)

```bash
cargo build --release
```

**System dependencies**: `gtk3`, `glib`, `cairo`, `glibc`.

### CLI binary (no GTK required)

```bash
cargo build --release --bin openaws-vpn-cli --no-default-features
```

### Usage (CLI)

```bash
openaws-vpn-cli /path/to/config.ovpn
```

The CLI will:
1. Parse the config and resolve DNS
2. Start OpenVPN to get the SAML URL
3. Open the browser (and print the URL for headless use)
4. Wait for SAML callback on port 35001
5. Connect with SAML credentials
6. Ctrl+C to disconnect

### Building the patched OpenVPN

```bash
bash scripts/patch-openvpn.sh
```

The `share/` directory (containing the patched `openvpn` binary) must be co-located with the built artifact at runtime, or set `OPENVPN_FILE` and `SHARED_DIR` env vars.

### Nix

A Nix flake is provided (`flake.nix`):
- `nix build` — builds the GUI binary (default)
- `nix build .#packages.<system>.cli` — builds the CLI binary
- `nix develop` — dev shell with all dependencies

## Architecture

The crate is split into a library (`src/lib.rs`) and two binaries:
- **Library** contains all GUI-agnostic logic: config parsing, DNS resolution, OpenVPN process management, SAML server, and the `Logger` trait.
- **GUI binary** (`src/main.rs`) adds GTK UI, state management, and the `Log` struct (GTK `TextView` logger implementing `Logger`).
- **CLI binary** (`src/bin/cli.rs`) orchestrates the VPN flow linearly using `StdoutLogger`.

The `Logger` trait (`src/logger.rs`) decouples logging from GTK. The GUI's `Log` struct implements it via `idle_add` for thread-safe GTK updates; the CLI's `StdoutLogger` just prints to stderr.

## Code Notes

- The codebase uses `Arc`/`Rc` extensively (GTK is reference-counted). This is intentional.
- Many `unwrap()` calls exist — panics will crash the app, which is a known issue.
- `pkexec` is used to run OpenVPN as root; this prompts the user for their password.
- There is no test suite at this time.
- The `gui` Cargo feature gates the `gtk` dependency. CLI builds exclude it entirely.

## Development Guidelines

- Keep changes minimal and focused; avoid unnecessary refactoring.
- Do not add tests unless explicitly requested (there is no existing test infrastructure).
- Do not upgrade dependency versions without explicit request — dependency versions are pinned intentionally.
- When touching GTK UI code, be aware that GTK callbacks are not `Send`; keep GTK calls on the main thread.
- Avoid introducing `unsafe` code.
- Shared logic goes in `src/lib.rs` modules; GUI-only code stays in the binary-side modules.
