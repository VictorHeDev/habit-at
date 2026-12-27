# Habit-at

A lightweight, self-hosted habit tracker. This repository is in the infrastructure setup stage.

## Rust checks

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo build --locked
```

## Frontend checks

```sh
cd web
npm ci
npm run check
npm run build
```
