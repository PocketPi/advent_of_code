# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Layout

Advent of Code solutions in Rust (edition 2024). Each year is a single Cargo package (e.g. `2026/`, package name `aoc`):

- `src/bin/dayNN.rs`: one binary per day, each with its own `main`. Cargo picks up new files here automatically; no `Cargo.toml` change needed.
- `src/lib.rs`: code shared between days, used from binaries as `aoc::...`. Currently only `read_input()`, which reads the file named by the first CLI argument (via `clap`) into a `String`. Each day does its own parsing.
- `inputs/dayNN_test` (the puzzle's example) and `inputs/dayNN_real` (the real puzzle input).

## Working style

The user is solving the puzzles themselves to learn Rust. Do not edit their code: explain errors, give hints, and point to the relevant APIs instead. Reading files and running builds, tests or the program to diagnose issues is fine. Favor readability over performance when suggesting changes. Only move shared code into `lib.rs` once more than one day actually needs it.

## Commands

Run from inside the year's directory (e.g. `2026/`):

```sh
cargo run --bin day01 -- inputs/day01_test   # run one day against its example input
cargo run --bin day01 -- inputs/day01_real   # run one day against the real input
cargo build
cargo test                 # run tests
cargo test <name>          # run a single test
cargo clippy
cargo fmt
```
