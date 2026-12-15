FROM rust:1.100.1-slim-trixie AS builder
WORKDIR /app

# There is no database during the build: query macros read .sqlx instead.
ENV SQLX_OFFLINE=true

COPY . .

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/todo-app /app/todo-app

FROM gcr.io/distroless/cc-debian13:nonroot

COPY --from=builder /app/todo-app /usr/local/bin/todo-app

ENV APP_HOST=0.0.0.0 \
    APP_PORT=8080 \
    APP_LOG_FORMAT=json
EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/todo-app"]