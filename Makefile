# Shortcuts for daily work. Run `make` to see the list.
# Every recipe line must start with a TAB, not spaces.

.DEFAULT_GOAL := help
.PHONY: help run test fmt lint doc doc-check migrate prepare prepare-check offline-check ci \
        docker-build docker-run docker-stop

help:
	@echo make run - start the server
	@echo make test - run all tests, needs PostgreSQL
	@echo make fmt - format the code
	@echo make lint - check formatting and clippy warnings
	@echo make doc - build the docs and open them in the browser
	@echo make doc-check - fail if the docs have a broken link or other warning
	@echo make migrate - apply new migrations to the database
	@echo make prepare - refresh .sqlx after changing a query
	@echo make prepare-check - fail if .sqlx is out of date
	@echo make offline-check - compile without a database, like Docker will
	@echo make ci - lint, doc-check, test and prepare-check before pushing
	@echo make docker-build - build the Docker image
	@echo make docker-run - run the image in the foreground, needs PostgreSQL
	@echo make docker-stop - stop it with SIGTERM, from a second terminal

run:
	cargo run

test:
	cargo test

fmt:
	cargo fmt

lint:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

# Most modules are private (`mod x;` in lib.rs), so without
# --document-private-items the docs would only show the five public ones.
DOC := cargo doc --no-deps --document-private-items

doc:
	$(DOC) --open

# Same as `RUSTDOCFLAGS="-D warnings" cargo doc`, but also works in PowerShell and cmd.
doc-check: export RUSTDOCFLAGS := -D warnings
doc-check:
	$(DOC)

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

ci: lint doc-check test prepare-check

NAME := todo-app

# host.docker.internal is this machine, seen from inside a container (Docker Desktop).
# The container reaches PostgreSQL through the port 5432 it publishes here.
DOCKER_ENV := -e DB_HOST=host.docker.internal -e DB_PORT=5432 \
    -e DB_USERNAME=postgres -e DB_PASSWORD=postgres -e DB_NAME=todo_db

docker-build:
	docker build -t $(NAME) .

# Foreground: logs stream here, --rm deletes the container once it stops.
docker-run:
	docker run --rm --name $(NAME) -p 127.0.0.1:8080:8080 $(DOCKER_ENV) $(NAME)

# Run from a second terminal: sends SIGTERM, like a real deploy does.
docker-stop:
	docker stop $(NAME)