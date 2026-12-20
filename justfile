default:
    @just --list

fmt:
    cargo fmt

lint:
    cargo fmt --all --check

clippy:
    cargo clippy

test:
    cargo test

check:
    cargo check

run:
    cargo run

repl:
    cargo run -- repl
