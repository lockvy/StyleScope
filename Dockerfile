FROM rust:bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src src
RUN cargo build --release --locked
FROM debian:bookworm-slim
COPY --from=build /app/target/release/stylescope /usr/local/bin/
COPY LICENSE THIRD_PARTY_NOTICES.md DEPENDENCIES.txt /usr/share/doc/stylescope/
USER 65532:65532
WORKDIR /data
ENTRYPOINT ["stylescope"]
