.PHONY: check-all

check-all: check lint test doc

check:
	@cargo fmt --all --check
	@cargo check --workspace --all-targets --all-features

lint:
	@cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
	@cargo nextest run --workspace --all-targets --all-features --no-tests=warn
	@cargo test --workspace --all-features --doc

doc:
	@cargo doc --workspace --all-features --no-deps
