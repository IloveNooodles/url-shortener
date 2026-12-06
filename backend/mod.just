export LIBRARY_PATH := "/opt/homebrew/opt/libiconv/lib:/opt/homebrew/opt/sqlite3/lib:" + env_var_or_default("LIBRARY_PATH", "")

check:
  cargo check --profile dev

clean:
  cargo clean

build:
  cargo build --profile dev

build-release:
  cargo build --release

run: migrate
  cargo build --profile dev && cargo run --profile dev

migrate:
  diesel migration run

redo-migrate:
  diesel migration redo
