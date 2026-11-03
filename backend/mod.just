export LIBRARY_PATH := "/opt/homebrew/opt/libiconv/lib:/opt/homebrew/opt/sqlite3/lib:" + env_var_or_default("LIBRARY_PATH", "")

check:
  cargo check --profile backend-dev

clean:
  cargo clean

build:
  cargo build --profile backend-dev

build-release:
  cargo build --release

build-docker:
  docker build

run: migrate
  cargo build --profile backend-dev && cargo run --profile backend-dev

migrate:
  diesel migration run

redo-migrate:
  diesel migration redo
