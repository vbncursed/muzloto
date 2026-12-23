FROM rust:1.100.1-slim-trixie AS protobuf

RUN apt-get update \
    && apt-get install -y --no-install-recommends protobuf-compiler libprotobuf-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY proto/ ./proto/

FROM protobuf AS descriptor
COPY gateway/envoy.yaml ./envoy.yaml
RUN protoc -I proto -I proto/vendor/googleapis \
    --include_imports --descriptor_set_out=proto.pb \
    proto/muzloto/game/v1/game.proto \
    && sed 's/address: host\.docker\.internal/address: room-service/' envoy.yaml > compose-envoy.yaml

FROM protobuf AS build
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates/ ./crates/
COPY services/ ./services/
RUN cargo build --locked --workspace

FROM debian:trixie-slim AS room-service
COPY --from=build /app/target/debug/room-service /usr/local/bin/room-service
USER 65534:65534
ENTRYPOINT ["/usr/local/bin/room-service"]

FROM debian:trixie-slim AS music-service
COPY --from=build /app/target/debug/music-service /usr/local/bin/music-service
USER 65534:65534
ENTRYPOINT ["/usr/local/bin/music-service"]

FROM debian:trixie-slim AS game-service
COPY --from=build /app/target/debug/game-service /usr/local/bin/game-service
USER 65534:65534
ENTRYPOINT ["/usr/local/bin/game-service"]

FROM envoyproxy/envoy:v1.40.2 AS envoy
COPY --from=descriptor /app/compose-envoy.yaml /etc/envoy/envoy.yaml
COPY --from=descriptor /app/proto.pb /etc/envoy/proto.pb
CMD ["-c", "/etc/envoy/envoy.yaml"]
