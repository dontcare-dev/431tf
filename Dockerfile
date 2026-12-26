FROM rust:1.85-bookworm AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
COPY api ./api
COPY static ./static
RUN cargo build --release --bin aether-site

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* && useradd --system --uid 10001 --create-home aether
WORKDIR /app
COPY --from=builder /app/target/release/aether-site /usr/local/bin/aether-site
ENV PORT=3000
EXPOSE 3000
USER aether
ENTRYPOINT ["aether-site"]
