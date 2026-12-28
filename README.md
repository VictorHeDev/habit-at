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

## Docker

Create `data/` before starting the service. Compose mounts this directory at
`/data`, so replacing the container does not replace the JSON file. The image
build excludes `data/`.

```sh
mkdir -p data
docker compose up -d --build
```

The service is available on `127.0.0.1:3142`; a Traefik route is not configured
yet. Its dedicated `habit-at-proxy` network is intended for Traefik. Compose
defaults to UID and GID 1000. Set `HABIT_UID` and `HABIT_GID` if the owner of
`data/` uses different IDs.

## Rust checks

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo build --locked
```

The Rust version is pinned in `rust-toolchain.toml`. To update it, change the
channel to a specific stable release, run the checks above and `cargo deny check`,
then open a PR. CI uses the same pin.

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
