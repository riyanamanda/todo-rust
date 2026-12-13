# Shortcuts for daily work. Run `make` to see the list.
# Every recipe line must start with a TAB, not spaces.

.DEFAULT_GOAL := help
.PHONY: help run test fmt lint migrate prepare prepare-check offline-check ci

help:
	@echo make run - start the server
	@echo make test - run all tests, needs postgres_db
	@echo make fmt - format the code
	@echo make lint - check formatting and clippy warnings
	@echo make migrate - apply new migrations to the database
	@echo make prepare - refresh .sqlx after changing a query
	@echo make prepare-check - fail if .sqlx is out of date
	@echo make offline-check - compile without a database, like Docker will
	@echo make ci - lint, test and prepare-check before pushing

run:
	cargo run

test:
	cargo test

fmt:
	cargo fmt

lint:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

migrate:
	sqlx migrate run

prepare:
	cargo sqlx prepare -- --all-targets

prepare-check:
	cargo sqlx prepare --check -- --all-targets

# Same as `SQLX_OFFLINE=true cargo check`, but also works in PowerShell and cmd.
offline-check: export SQLX_OFFLINE := true
offline-check:
	cargo check --all-targets

ci: lint test prepare-check