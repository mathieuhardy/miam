.PHONY: check

check:
	@cargo fmt --all --check
	@cargo check --workspace --all-targets --all-features
	@cargo clippy --workspace --all-targets --all-features -- -D warnings
	@cargo nextest run --workspace --all-targets --all-features --no-tests=warn
	@cargo test --workspace --all-features --doc
	@cargo doc --workspace --all-features --no-deps
