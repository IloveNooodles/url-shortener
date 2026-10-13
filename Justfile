export LIBRARY_PATH := "/opt/homebrew/opt/libiconv/lib:/opt/homebrew/opt/sqlite3/lib:" + env_var_or_default("LIBRARY_PATH", "")

check:
  cargo check

clean:
  cargo clean

build:
  cargo build

build-release:
  cargo build --release

build-docker:
  docker build

run: migrate
  cargo build && cargo run

migrate:
  diesel migration run

redo-migrate:
  diesel migration redo

dev-frontend:
  cd frontend && trunk serve --open

