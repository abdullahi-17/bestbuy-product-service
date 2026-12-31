.PHONY: check run
check:
	cargo test --locked
	cargo build --locked

run:
	cargo run --locked
