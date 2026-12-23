# Muzloto

Muzloto is a music bingo game with a desktop-style interface designed for phones. Players listen to music and mark the songs they recognize on their cards.

The project currently includes a home screen and a gRPC service with a readiness check.

## Project structure

| Directory | Purpose |
| --- | --- |
| `backend/services/game-service` | Game microservice built with Rust, Tokio, and Tonic |
| `backend/crates/game-api` | Rust client and server interfaces generated from Protobuf |
| `backend/proto` | Versioned gRPC contracts |
| `backend/gateway` | Envoy gateway for translating between HTTP/JSON and gRPC |
| `frontend` | React, Vite, TypeScript, Yarn, Oxlint, and Oxfmt |

Services communicate over gRPC. The browser sends HTTP requests with JSON to `/api/`. Envoy maps each request to an RPC using the `google.api.http` annotations in the `.proto` files.

On the frontend, `src/app` starts the application and loads global styles. The home page and its public export live in `src/pages/home`.

## Run with Docker Compose

From the repository root, start the frontend, Envoy, and the gRPC service together.

```sh
docker compose up --build --wait
```

Open [Muzloto](http://127.0.0.1:5173) in your browser. Compose checks readiness by sending an API request through Vite. The image build generates the Protobuf descriptor for Envoy.

```sh
curl --fail http://127.0.0.1:5173/api/v1/game/health
```

The expected response is `{"ready":true}`. If port 5173 is busy, run `MUZLOTO_FRONTEND_PORT=5174 docker compose up --build --wait` and use port 5174 instead. Run `docker compose down` to stop the services.

## Development checks

The backend requires Rust installed through `rustup` and the Protobuf compiler `protoc` on your `PATH`. The project pins the Rust version in `backend/rust-toolchain.toml`.

```sh
cd backend
cargo check --workspace --locked
cargo fmt --all --check
```

From the repository root, install the frontend dependencies, run the checks, and start the development server.

```sh
cd frontend
yarn install --immutable
yarn lint
yarn format:check
yarn typecheck
yarn dev
```

Run `yarn build` in `frontend` to create a production build. During local development, Vite proxies `/api/` requests to `127.0.0.1:8080`.

### Code style

Aim for 100 characters per line. Use four spaces for Rust and two for frontend code, Protobuf, YAML, and JSON. Editor settings live in `.editorconfig`. To format the code, run `cargo fmt --all` in `backend` and `yarn format` in `frontend`.

When a handwritten file reaches about 300 lines, consider extracting a self-contained module or component during review.

## Run the API separately

Start the gRPC service from the `backend` directory.

```sh
cargo run --locked -p game-service
```

In a second terminal, open the same directory, generate the Protobuf descriptor, and start Envoy with Docker Desktop.

```sh
protoc -I proto -I proto/vendor/googleapis \
  --include_imports --descriptor_set_out=gateway/proto.pb \
  proto/muzloto/game/v1/game.proto

docker run --rm -p 127.0.0.1:8080:8080 \
  -v "$PWD/gateway:/etc/envoy:ro" \
  envoyproxy/envoy:v1.40.2 -c /etc/envoy/envoy.yaml
```

Envoy connects to the service at `host.docker.internal:50051`. When the service is ready, `curl --fail http://127.0.0.1:8080/api/v1/game/health` returns `{"ready":true}`.
