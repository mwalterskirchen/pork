# 🐷 pork

> Port Killer. Kill the process listening on any port.

`pork` finds whatever process is holding a TCP port and kills it. It replaces the usual `lsof -i :3000`, then copy-paste the PID into `kill` routine with one command.

## Features

- Give it a port and it does the rest.
- Sends `SIGTERM` by default, with `--force` to escalate to `SIGKILL`.
- Prints what it killed and where.
- A single self-contained Rust binary. Nothing to install to run it.

## Installation

### From crates.io

```bash
cargo install pork
```

### From source

```bash
git clone https://github.com/maxwalterskirchen/pork.git
cd pork
cargo install --path .
```

## Usage

```bash
pork <PORT> [OPTIONS]
```

Kill whatever is listening on port `3000`:

```bash
pork 3000
```

```
Killed node (pid 48213) on port 3000
```

Force-kill an unresponsive process with `SIGKILL`:

```bash
pork 3000 --force
```

### Options

| Flag | Description |
| --- | --- |
| `-f`, `--force` | Send `SIGKILL` instead of the default `SIGTERM`. |
| `-h`, `--help` | Print help. |
| `-V`, `--version` | Print version. |

> [!NOTE]
> `pork` looks at **TCP** listeners. The graceful `SIGTERM` lets a process clean up before exiting; reach for `--force` only when it refuses to stop.

> [!WARNING]
> Killing a process can result in unsaved work or data loss. Make sure the port belongs to the process you actually intend to stop.

## How it works

`pork` resolves the process bound to the given port via the [`listeners`](https://crates.io/crates/listeners) crate, then delivers a signal through [`nix`](https://crates.io/crates/nix). Argument parsing is handled by [`clap`](https://crates.io/crates/clap).

## Building

```bash
cargo build --release
```

The compiled binary lands in `target/release/pork`.
