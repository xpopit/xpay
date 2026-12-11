.PHONY: fmt clippy test up down g14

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

# Anchor paths to this Makefile's directory so the target works from any cwd.
G14_DIR := $(patsubst %/,%,$(dir $(lastword $(MAKEFILE_LIST))))

g14:
	cd "$(G14_DIR)/../android/notification-forwarder/native" && cargo test
	cd "$(G14_DIR)/../android/notification-forwarder" && python3 test_server.py
