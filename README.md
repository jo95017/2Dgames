# Retro 2D games

## Overview

A set of retro-style 2D games in Rust with modern graphics, for macOS and Raspberry
Pi 5. They are native programs, not browser games.

| Game | Status |
|------|--------|
| **Storm Petrel**: fly a jump jet from a carrier through a hostile island chain and back | In development |

The design brief is in [docs/plans/storm-petrel.md](docs/plans/storm-petrel.md).

## Setup

Install [Rust](https://rustup.rs). On Raspberry Pi OS, also install:

```sh
sudo apt install build-essential pkg-config libasound2-dev
```

The Raspberry Pi build has not been tried yet.

## Usage

```sh
cargo run --release --bin storm-petrel
cargo run --release --bin storm-petrel -- --help
```

To check a picture without watching the window, save frames at chosen game times:

```sh
cargo run --release --bin storm-petrel -- --autopilot --capture shot.png --at 5,30
```

The sounds are synthesised by `python3 tools/gen_audio.py`, which needs numpy and
ffmpeg.
