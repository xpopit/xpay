BUN ?= bun
VERSION ?= $(shell git describe --always --dirty 2>/dev/null || echo dev)

.PHONY: build build-paymux build-home build-examples clean dev run-home test test-memory test-pg test-all fmt ci run-dev kill docker worktrees worktrees-paths worktrees-ssh

GOBUILD = CGO_ENABLED=0 go build -trimpath

# The hub and the public website into bin/. The example programs are not
# needed to run Paymux (CI's go vet compiles them); make build-examples builds them.
build: build-paymux build-home
	@ls -1 bin/

# Remove the binaries, the UI builds, test output and the frontend dependencies
# (make build reinstalls them). Never touches data/ or .env.
clean:
	rm -rf bin web/static/dashboard coverage frontend/test-results frontend/playwright-report
	rm -rf frontend/node_modules
	find cmd/paymux-home/dist -mindepth 1 ! -name .keep -exec rm -rf {} +

# The payment hub (with the dashboard frontend embedded).
build-paymux: frontend
	$(GOBUILD) -ldflags "-s -w -X github.com/velixio/paymux/pkg/hub.Version=$(VERSION)" -o bin/paymux ./cmd/paymux

# Public website: independent binary, no payment-hub configuration or database.
build-home: frontend-home
	$(GOBUILD) -ldflags "-s -w" -o bin/paymux-home ./cmd/paymux-home

# Example programs (on request only): an API client, a framework-mode hub and
# a remote connector.
build-examples:
	$(GOBUILD) -o bin/example-api-client ./examples/api-client
	$(GOBUILD) -o bin/example-framework ./examples/framework
	$(GOBUILD) -o bin/example-remote-connector ./examples/remote-connector

# Build everything, then run the hub (PAYMUX_LISTEN, default from .env) and the
# public website (HOME_LISTEN) together. Ctrl-C stops both.
HOME_LISTEN ?= 0.0.0.0:8051
dev: SHELL := /bin/bash
dev: build
	@./bin/paymux-home -listen $(HOME_LISTEN) & home=$$!; \
	./bin/paymux & hub=$$!; \
	echo "website: http://$(HOME_LISTEN)"; \
	trap 'kill $$home $$hub 2>/dev/null' INT TERM; \
	wait -n $$home $$hub; status=$$?; \
	kill $$home $$hub 2>/dev/null; wait; exit $$status

run-home:
	$(BUN) run --cwd frontend dev:home

# The hub image (build context = the repository root).
docker:
	docker build -f deploy/docker/Dockerfile --build-arg VERSION=$(VERSION) -t paymux:$(VERSION) -t paymux:latest .

# PKGS narrows the test targets to some packages (scripts/ci.sh test N/M shards the suite).
PKGS ?= ./...

test:
	go test -race -timeout 30m $(PKGS)

# Validates the supplemental .memory/ layer (record contract, context policy,
# INDEX.json coverage, secrets scan) — Phase 1 D-07 proof vehicle.
test-memory:
	go test ./internal/memorycheck/...

test-pg:
	@set -e; \
	pg_reachable() { \
		u="$$1"; \
		hp=$$(printf '%s\n' "$$u" | sed -n 's#^[a-zA-Z][a-zA-Z0-9+.-]*://##p' | sed 's#^[^@/]*@##' | cut -d/ -f1); \
		[ -n "$$hp" ] || return 2; \
		h="$${hp%%:*}"; p="$${hp##*:}"; \
		[ "$$h" != "$$p" ] || p=5432; \
		if command -v nc >/dev/null 2>&1; then nc -z -w 3 "$$h" "$$p" >/dev/null 2>&1; \
		elif command -v bash >/dev/null 2>&1; then bash -c "exec 3<>/dev/tcp/$$h/$$p" 2>/dev/null; \
		else return 2; fi; \
	}; \
	reason="PAYMUX_TEST_POSTGRES_URL is unset"; \
	url="$$PAYMUX_TEST_POSTGRES_URL"; \
	rc=0; [ -z "$$url" ] || pg_reachable "$$url" || rc=$$?; \
	if [ "$$rc" -eq 1 ]; then \
		if [ -n "$${CI:-}" ] || [ -n "$${GITHUB_ACTIONS:-}" ]; then \
			echo "test-pg: PAYMUX_TEST_POSTGRES_URL is set but nothing is listening: $$url" >&2; \
			echo "test-pg: in CI the URL must point at a live database" >&2; \
			exit 1; \
		fi; \
		echo "test-pg: PAYMUX_TEST_POSTGRES_URL is not listening ($$url); starting an ephemeral postgres:17 instead" >&2; \
		reason="PAYMUX_TEST_POSTGRES_URL ($$url) is not listening"; \
		url=""; \
	fi; \
	if [ -z "$$url" ]; then \
		command -v docker >/dev/null 2>&1 || { echo "test-pg: $$reason and docker is unavailable to start postgres:17" >&2; exit 1; }; \
		cid=$$(docker run -d --rm -e POSTGRES_PASSWORD=paymux -e POSTGRES_DB=paymux -p 127.0.0.1::5432 postgres:17); \
		trap 'docker rm -f $$cid >/dev/null 2>&1' EXIT; \
		port=$$(docker port $$cid 5432/tcp | head -n1 | sed 's/.*://'); \
		url="postgres://postgres:paymux@127.0.0.1:$$port/paymux?sslmode=disable"; \
		ready=0; \
		for i in $$(seq 1 120); do \
			if docker exec $$cid psql "postgres://postgres:paymux@127.0.0.1:5432/paymux?sslmode=disable" -v ON_ERROR_STOP=1 -Atc 'select 1' >/dev/null 2>&1; then ready=1; break; fi; \
			sleep 1; \
		done; \
		if [ "$$ready" != 1 ]; then \
			echo "test-pg: postgres:17 (container $$cid) never served a query" >&2; \
			docker logs "$$cid" 2>&1 | tail -30 >&2 || true; \
			exit 1; \
		fi; \
		rc=0; pg_reachable "$$url" || rc=$$?; \
		if [ "$$rc" -eq 1 ]; then \
			echo "test-pg: postgres:17 (container $$cid) is not reachable at $$url; docker context not local?" >&2; \
			docker logs "$$cid" 2>&1 | tail -20 >&2 || true; \
			exit 1; \
		fi; \
	fi; \
	PAYMUX_TEST_POSTGRES_URL="$$url" PAYMUX_REQUIRE_PG=1 go test -race -timeout 30m $(PKGS)

test-all: test test-pg

fmt:
	gofmt -w .

ci:
	scripts/ci.sh

.PHONY: e2e-full
e2e-full:
	bash scripts/e2e-full.sh

run-dev:
	go run ./cmd/paymux

# Stop every running paymux server of this user (matches the process name
# exactly, so it never hits a shell whose command line mentions paymux).
kill:
	@pkill -x -u "$$(id -u)" paymux-home && echo "stopped paymux-home" || true
	@if pkill -x -u "$$(id -u)" paymux; then \
		for i in $$(seq 1 50); do pgrep -x -u "$$(id -u)" paymux >/dev/null || exit 0; sleep 0.1; done; \
		echo "paymux still running after 5s; sending SIGKILL" >&2; pkill -9 -x -u "$$(id -u)" paymux; \
	else echo "no paymux running"; fi

.PHONY: frontend frontend-home frontend-install
frontend-install:
	$(BUN) install --cwd frontend --frozen-lockfile

frontend: frontend-install
	$(BUN) run --cwd frontend typecheck
	$(BUN) run --cwd frontend build:dashboard

frontend-home: frontend-install
	$(BUN) run --cwd frontend typecheck
	$(BUN) run --cwd frontend build:home

# Sibling git worktrees for parallel frontend/backend/module work (SSH-friendly).
# See docs/dev-worktrees.md
worktrees:
	@bash scripts/worktrees.sh setup

worktrees-paths:
	@bash scripts/worktrees.sh paths

worktrees-ssh:
	@bash scripts/worktrees.sh ssh-hint
