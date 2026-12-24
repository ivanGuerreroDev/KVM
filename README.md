<div align="center">

<img src="site/logo.svg" width="128" height="128" alt="">

# Sidehop

**One keyboard and mouse for two Macs.**

Push the pointer past the edge of your screen and it hops to the Mac beside it.<br>
Your keyboard and your clipboard go with it.

[Website](https://ivanguerrerodev.github.io/Sidehop/) · [Download](https://github.com/ivanGuerreroDev/Sidehop/releases/latest) · [Guide](https://ivanguerrerodev.github.io/Sidehop/docs/) · [Español](README.es.md)

[![CI](https://github.com/ivanGuerreroDev/Sidehop/actions/workflows/ci.yml/badge.svg)](https://github.com/ivanGuerreroDev/Sidehop/actions/workflows/ci.yml)

<img src="site/hop.svg" width="820" alt="A pointer copies text on one Mac, hops to the Mac beside it and pastes it there">

</div>

## What it does

- **Pointer and keyboard**: clicks, double-clicks, dragging, scrolling and every shortcut go to the Mac that has the pointer.
- **Clipboard**: text of up to 1 MiB, in both directions. It skips what password managers mark as private.
- **Encrypted**: traffic goes straight between your Macs with the [Noise](https://noiseprotocol.org) protocol and a 256-bit secret. No servers, accounts or telemetry.
- **No stuck keys**: each key is released on the Mac where you pressed it, and losing the connection releases everything.
- **Always a way back**: `Control + Option + Command + Escape` returns the pointer.
- **A native app**: SwiftUI in the menu bar, with a Rust engine.

If both Macs use the same Apple Account, Apple's Universal Control is built in and also moves files. Sidehop is for Macs that don't, such as one for work and one of your own, and for people who want to read the code that sees their keyboard.

## Install

You need macOS 14 or later on both Macs, with Apple silicon or Intel.

1. Download `Sidehop.dmg` from the [latest release](https://github.com/ivanGuerreroDev/Sidehop/releases/latest) and drag **Sidehop** to **Applications**, on both Macs.
2. Apple hasn't certified the app, so macOS blocks the first launch. Click **Done**, then **System Settings > Privacy & Security > Open Anyway**.
3. On the Mac with the keyboard, copy the code. On the other one, paste it.
4. Allow the permissions, and choose the side where the other Mac is.

The app's interface is in Spanish for now. The [guide](https://ivanguerrerodev.github.io/Sidehop/docs/) translates each step and covers common problems.

## Status

This is an early version. Crossing between two real Macs works, and automated tests cover the logic, the encryption and the setup screens. These are still open:

- Latency hasn't been measured, and the Intel build hasn't been tried on an Intel Mac.
- No outside expert has audited the security. Read the [threat model](SECURITY.md) (in Spanish).
- [Rattle](https://github.com/anthropics/rattle) hasn't checked the core yet.

## Why Rattle

The logic in [`core/`](core/src) is written for the Rust dialect of Rattle, Anthropic's verifiable language, with no dependencies and no `unsafe`. Rattle only builds programs for x86-64 Linux, so **what runs on your Mac is compiled by `rustc`**, and Rattle is meant to check that same source. The rest of the app will move to Rattle when it supports macOS. [docs/RATTLE.md](docs/RATTLE.md) says what can and can't be claimed.

## Contribute

```sh
cargo test --workspace
./scripts/test-ui.sh
./scripts/build-dmg.sh
```

Good places to start: an English interface, finding the other Mac automatically, and images on the clipboard. Issues in English or Spanish are welcome.

The technical documents are in Spanish: [contributing](CONTRIBUTING.md), [specification](docs/SPEC.md), [architecture](docs/ARCHITECTURE.md), [wire protocol](docs/PROTOCOL.md), [design decisions](docs/adr) and [roadmap](docs/ROADMAP.md).

## License

[MIT](LICENSE)
