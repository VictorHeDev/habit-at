# Habit-at

A lightweight, self-hosted habit tracker. This repository is in the infrastructure setup stage.

## Local backend

From the repository root, build the frontend and start the backend with a
gitignored data file:

```sh
cd web
npm ci
npm run build
cd ..
mkdir -p data
HABIT_DATA_PATH=data/habits.json cargo run
```

The server listens on `127.0.0.1:3141` and serves the frontend from `web/dist`.
Rebuild the frontend after changes. The data directory must stay separate from
the frontend directory.

`HABIT_DATA_PATH` selects `data/habits.json`. Create the `data/` directory, but
not the JSON file: the app creates it on the first check-in. If the file
already exists, it must contain the required fields, for example
`{"version": 1, "exercise": []}`. An empty object is invalid.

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
npm run lint
npm run format:check
npm test
npm run build
```
