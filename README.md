# Muzloto

Muzloto is a music bingo game with a desktop-style interface designed for phones. Players listen to music and mark the songs they recognize on their cards.

Hosts can create rooms, remove players and block a browser for the life of a room. Everyone in the lobby can share a six-digit code or a QR invitation.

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

## Invite players over Wi-Fi

By default, only the local computer can reach the frontend. On a trusted network, replace the example IP with your computer’s LAN address and run the following command.

```sh
MUZLOTO_FRONTEND_HOST=192.168.1.10 docker compose up --build --wait
```

Open `http://192.168.1.10:5173` on the host device **before creating the room**. Select **Пригласить** to show the QR code or copy the room number. A player on the same network can scan the code, enter a name and join. The QR contains only the site address and `/join/{code}`. A phone cannot use the host computer’s localhost address.

Only the frontend is published. Use HTTP only for trusted local testing. For production, serve the contents of `frontend/dist` over HTTPS, route `/join/{code}` to `index.html` and proxy `/api/` to Envoy with the Authorization and X-Browser-Id headers intact. Keep the Vite development server private.

## Room controls

Use the menu beside **Пригласить** in the lobby. For a regular player, **На главную** keeps the seat and allows resuming from the same browser.

For the host, **На главную** immediately ends a room with no other players. Otherwise the host sees a recovery code and the next host’s name. Confirming releases the former host’s seat and transfers control to the earliest remaining player in join order. Admission, blocks and pending requests stay in place. If that player leaves before confirmation, reopen the dialog to check the new successor.

- **Закрыть вход** pauses admission by code and QR. Current players stay connected. The host can review return requests in the lobby. **Открыть вход** allows new players again. Changing admission clears outstanding requests and approvals.
- **Выйти из комнаты** shows a personal recovery code. Save it privately before confirming. Confirmation releases your name immediately. Cancelling leaves your membership intact.
- **Завершить комнату** asks the host to confirm, disconnects everyone and invalidates invitations, requests and recovery codes. Players see a notice on their next refresh.

Only players who left voluntarily can request readmission while entry is closed. Open the invitation or try joining by room number, then select **Восстановить участие**. Enter your previous name. On another browser, also enter the personal recovery code. Wait for the host to approve and choose a different name if yours is taken. A successful return consumes the code.

A single game-service process holds rooms, blocks, requests and retired room numbers in memory. Restarting it clears this state. If a number is reused after a restart, an old invitation may point to a different room.

## Sessions and moderation

The host can return from the home screen using the same browser profile and site address. Each room allows one active membership per browser identifier. Removed players can join again when admission is open. Blocking prevents rejoining even with a new name. The host cannot undo a block. A different browser profile or cleared site data bypasses this anonymous restriction. Clearing site data also loses host access.

Create and join requests use a unique `requestId`, a random 16-byte `X-Browser-Id` and an independent 32-byte session secret sent as `Authorization: Bearer <secret>`. Encode both random values in lowercase hexadecimal. Reuse the same values only when retrying the same attempt. Keep the browser identifier stable across attempts. Reading a room and moderating players require an active room token. The host can POST `{"action":"REMOVE"}` or `{"action":"BLOCK"}` to `/api/v1/rooms/{code}/players/{player_id}/moderate`.

All routes below are relative to `/api/v1/rooms/{code}`. Deploy the service, gateway descriptor and frontend together.

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/access` | Check admission without joining |
| POST | `/access` | Set admission to `OPEN` or `CLOSED` as host |
| POST | `/host/home` | End a solo room immediately or prepare a host departure for confirmation via `/leave` |
| POST | `/leave/prepare`, `/leave` | Preview a recovery code, then confirm with the draft ID |
| POST | `/returns` | Request a return with a separate bearer secret |
| GET | `/returns/{id}` | Poll with the requesting browser ID and return secret |
| POST | `/returns/{id}/decision` | Approve or decline as host |
| POST | `/join` | Redeem an approval with `returnId`, `returnSecret` and a fresh session token |
| POST | `/end` | End the room as host |

## Development checks

The backend requires Rust installed through `rustup` and the Protobuf compiler `protoc` on your `PATH`. The project pins the Rust version in `backend/rust-toolchain.toml`.

```sh
cd backend
cargo check --workspace --locked
cargo test --locked -p game-service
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
