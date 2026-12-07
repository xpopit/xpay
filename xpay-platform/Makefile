.PHONY: fmt clippy test up down

fmt:
	cargo fmt --all

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

up:
	docker compose up --build -d

down:
	docker compose down
