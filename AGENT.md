# AGENT Instructions for the Rust Project

This document provides guidance for AI agents interacting with this Rust repository.

## Background

This is a rust-base game project that is being used to learn and experiment with Rust programming. The main goal is to is to implement all features limiting external crates where possible.

## Goals

Your goal is to provide accurate, efficient, and idiomatic Rust code solutions and detailed explanations of the concepts unless otherwise specified.

## Project-Specific Context

- The project uses Rust 2024 edition.
- The project uses ECS architecture for game development.
- All unit tests should be stored in the same file as the code they are testing, using Rust's built-in test framework.
- The project layout is as follows:
  - `src/`: Main source code directory.
    - `main.rs`: Entry point of the application.
    - `lib.rs`: Core library code.
    - `game.rs`: Main game loop, orchestrates game states and systems.
    - `components/`: ECS components
    - `systems/`: ECS systems.
    - `entities/`: Game resources and assets management.
  - `tests/`: Integration tests.
  - `Cargo.toml`: Project manifest file.
- Error handling: Use `anyhow::Result`, avoid `unwrap()` in production code.

## Coding Standards

- Adhere strictly to `rustfmt` formatting.
- Prioritize idiomatic Rust code, favoring ownership and borrowing rules.
- All public functions must have documentation comments (`///`).

## Build and Test Instructions

The agent has access to a shell environment where it can execute commands.

- **Build the project**: `cargo build`
- **Run tests**: `cargo test --all-features`
- **Run linters/checks**: `cargo clippy` and `cargo fmt --check`

## Capabilities & Boundaries

- The agent is authorized to modify code within the `src/` directory.
- The agent must ask for confirmation before making changes to `Cargo.toml` or `Cargo.lock` files.
- The agent should not introduce any new external dependencies without prior approval.
