# Habit-at

A lightweight, self-hosted habit tracker. This repository is in the infrastructure setup stage.

## Local backend

Create a gitignored `data/` directory and point `HABIT_DATA_PATH` at a JSON
file inside it, then run `cargo run`:

```sh
mkdir -p data
HABIT_DATA_PATH=data/habits.json cargo run
```

The server listens on `127.0.0.1:3141`.
It provides `GET /health`, `GET /api/exercise`, and
`PUT /api/exercise/YYYY-MM-DD` with a JSON body such as
`{"exercised": true}`. The API is not authenticated.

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
