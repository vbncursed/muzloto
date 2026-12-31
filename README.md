# Muzloto

Muzloto is a music bingo game with a desktop-style interface designed for phones. A host plays local MP3 clips for everyone in the room. Players mark numbers on printed cards and follow a matching digital card on their phones.

Hosts can create rooms, remove players and block a browser for the life of a room. Everyone in the lobby can share a six-digit code or a QR invitation.

## Project structure

| Directory | Purpose |
| --- | --- |
| `backend/services/room-service` | Sessions, admission, card reservations, gRPC orchestration and durable room state |
| `backend/services/game-service` | Stateless draw engine, card selection, round rules, ties and scoring |
| `backend/services/music-service` | Fixed music catalogue, validation and clip reads |
| `backend/crates/game-api` | Rust client and server interfaces generated from Protobuf |
| `backend/proto` | Versioned gRPC contracts |
| `backend/gateway` | Envoy gateway for translating between HTTP/JSON and gRPC |
| `frontend` | React, Vite, TypeScript, Yarn, Oxlint, and Oxfmt |

Services communicate over gRPC. The browser sends HTTP requests with JSON to `/api/`. Envoy maps each request to an RPC using the `google.api.http` annotations in the `.proto` files.

On the frontend, `src/app` starts the application and loads global styles. The home page and its public export live in `src/pages/home`.

## Prepare a playlist

Install Python 3, FFmpeg and ffprobe. Run one of these commands from the repository root with an empty `media/` directory.

```sh
# Use up to 90 MP3s from a folder. Fill missing slots with generated melodies.
python3 tools/prepare_music.py "/path/to/music" --demo-fill

# Alternatively, create a complete demo set without a music library.
python3 tools/prepare_music.py --demo-fill
```

Files are sorted by path. Number 1 maps to `media/tracks/01.mp3` through number 90 at `90.mp3`. The importer extracts up to 30 seconds from each original and generates 12-second demo melodies. It leaves originals untouched. Use music you have permission to play. The audio and `media/playlist.json` stay out of Git.

The JSON array has one entry per clip, for example `{"number":1,"artist":"Band","title":"Song","file":"01.mp3","startSeconds":0,"durationSeconds":30}`. Timing is relative to the extracted clip. Each file must be a non-empty MP3 up to 3,000,000 bytes. Keep the mapping fixed while rooms are active. To replace the collection, prepare a separate folder with `--out`, switch it in between sessions, then recreate the music service. An incomplete collection leaves the lobby available but prevents starting a game.

## Play a game

1. Print [40 numbered cards](frontend/public/cards.pdf) at actual size, four cards on each A4 sheet. Each card has 36 different numbers. Each number from 1 to 90 appears on 16 cards.
2. The host creates a room and shares the QR invitation. Each of 2–40 players selects the number printed on their card. Selection means ready. Occupied cards are unavailable. The host has no card.
3. Choose a [draw mode](#draw-modes) and start the game. In random mode press **Первый трек**. Only the host plays audio. **Следующий трек** plays a new clip and reveals its number. Pause and replay never draw a new number. Refreshing the page restores game state. Resume sound with a tap.
4. Round one requires a complete row. Round two requires a row and a column. Round three also requires either full corner-to-corner diagonal. Marks carry over. The engine checks on every draw and at the start of each new round. Everyone who qualifies together wins, including previous winners.
5. The host advances rounds manually. **Новая игра** clears marks and keeps cards reserved. Each player confirms their card or selects a free replacement. The room menu shows match history, winners and cumulative results.

While playing, admission stays closed and the host cannot leave or transfer control. Registered players may recover their seats with host approval. The host can end a match early with confirmation. Ending the room is a separate action that ends access to its history.

## Run with Docker Compose

From the repository root, start the frontend, Envoy, all three Rust services and PostgreSQL 19. For a private installation, set a unique URL-safe `POSTGRES_PASSWORD` in the ignored root `.env` file before initializing the database. The fallback password is for local development only.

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

Compose serves the production build with Vite preview for local testing. To install Muzloto,
open the app on localhost or a trusted HTTPS origin and select Install or Add to Home Screen.
A plain HTTP LAN address does not support service workers on phones. The service worker caches
the app shell and printable cards. Joining rooms, playing and loading audio require a connection.
Close all app windows and reopen to activate a pending update.

Only the frontend is published. Use HTTP only for trusted local testing. For production, serve the contents of `frontend/dist` over HTTPS, route `/join/{code}` to `index.html` and proxy `/api/` to Envoy with the Authorization and X-Browser-Id headers intact. Keep the Vite development server private.

## Production deployments

The [production site](https://muzloto.vbncursed.site) uses the Caddy target of
`frontend/Dockerfile` and `compose.production.yaml`. Only HTTP and HTTPS are published.
All six services restart automatically. PostgreSQL and Caddy use persistent volumes.
Local Compose still runs the preview target.

A push to `main` deploys after both CI jobs succeed. Pull requests run the checks only.
The GitHub environment `production` allows only the `main` branch. It holds the
`DEPLOY_KEY` secret and the `DEPLOY_KNOWN_HOST` variable (one verified Ed25519 known_hosts
line with the server address). The dedicated SSH account accepts a commit ID on stdin.
Its root-owned authorized_keys entry forces `sudo -n /usr/local/sbin/muzloto-deploy`
with `restrict`. The sudo rule allows only that executable without arguments.

The administrator installs `deploy/deploy.sh` as root at that path with mode 0755.
Changes to the installed script require a separate administrator review and installation.
The server keeps the private `.env` and `media/` under `/opt/muzloto`. Never commit them.
The script checks the main revision before and after building, then switches the
`muzloto` Compose project to release-specific images. A failed startup or HTTPS health
check restores the previous application images. Database migrations must be backwards
compatible. The script does not restore database contents.

Check the live revision in `/opt/muzloto/REVISION` and containers with
`docker ps --filter label=com.docker.compose.project=muzloto`. The initial unversioned
Compose files are for fallback only. Retry a failed release by re-running the failed
deployment job while its commit is still the tip of main.

## Draw modes

Before each match the host chooses **Случайно** (random, the default) or **Бочонки**
(physical barrels). The choice is fixed until the match ends. Random draws count when
playback starts. With physical barrels the host enters a number from 1 to 90, starts its
clip and presses **Засчитать**. Changing the number before confirmation cancels the preview.
The host can replay any number, but each number counts only once across all three rounds.

## Room controls

Use the menu beside **Пригласить** in the lobby. For a regular player, **На главную** keeps the seat and allows resuming from the same browser.

Outside a running game, the host’s **На главную** action immediately ends a room with no other players. Otherwise the host sees a recovery code and the next host’s name. Confirming releases the former host’s seat and transfers control to the earliest remaining player in join order. Admission, blocks and pending requests stay in place. If that player leaves before confirmation, reopen the dialog to check the new successor.

- **Закрыть вход** pauses admission by code and QR. Current players stay connected. The host can review return requests in the lobby. **Открыть вход** allows new players again. Changing admission clears outstanding requests and approvals.
- **Выйти из комнаты** shows a personal recovery code. Save it privately before confirming. Confirmation releases your name immediately. Cancelling leaves your membership intact.
- **Завершить комнату** asks the host to confirm, disconnects everyone and invalidates invitations, requests and recovery codes. Players see a notice on their next refresh.

Only players who left voluntarily can request readmission while entry is closed. Open the invitation or try joining by room number, then select **Восстановить участие**. Enter your previous name. On another browser, also enter the personal recovery code. Wait for the host to approve and choose a different name if yours is taken. A successful return consumes the code.

PostgreSQL persists rooms, memberships, admission and return requests, the active draw order, history, printed card layouts and music metadata. The named `game-data` volume survives container restarts and `docker compose down`. Removing volumes erases that data. Migrations run at startup. Treat the database and backups as sensitive because snapshots contain session credentials. Keep the database private.

Envoy exposes only the room API. The room service authorizes callers, sends a game snapshot and command to the engine, then checks the snapshot again under a database row lock before committing. Stale commands fail without changing game state. The music service mounts the local media directory read-only and serves clips over internal gRPC. The public clip route requires the host session and allows the current or next track in random mode. While a manual draw is in progress, the host can preview any of the 90 clips.

## Sessions and moderation

The host can return from the home screen using the same browser profile and site address. Each room allows one active membership per browser identifier. Removed players can join again when admission is open. Blocking prevents rejoining even with a new name. The host cannot undo a block. A different browser profile or cleared site data bypasses this anonymous restriction. Clearing site data also loses host access.

Create and join requests use a unique `requestId`, a random 16-byte `X-Browser-Id` and an independent 32-byte session secret sent as `Authorization: Bearer <secret>`. Encode both random values in lowercase hexadecimal. Reuse the same values only when retrying the same attempt. Keep the browser identifier stable across attempts. Reading a room and moderating players require an active room token. The host can POST `{"action":"REMOVE"}` or `{"action":"BLOCK"}` to `/api/v1/rooms/{code}/players/{player_id}/moderate`.

All routes below are relative to `/api/v1/rooms/{code}`. Deploy the service, gateway descriptor and frontend together.

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/play` | Submit a command with `requestId`, current `revision`, `action` and optional `card` |
| GET | `/clips/{number}` | Fetch an authorized MP3 as base64 JSON |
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
cargo test --workspace --locked
cargo fmt --all --check
```

From the repository root, install the frontend dependencies, run the checks, and start the development server.

```sh
cd frontend
yarn install --immutable
yarn lint
yarn format:check
yarn typecheck
yarn test
yarn build
yarn dev
```

Use Corepack with the Yarn version pinned in `package.json`. Run `yarn build` in `frontend` to create a production build. During local development, Vite proxies `/api/` requests to `127.0.0.1:8080`.

### Code style

Aim for 100 characters per line. Use four spaces for Rust and two for frontend code, Protobuf, YAML, and JSON. Editor settings live in `.editorconfig`. To format the code, run `cargo fmt --all` in `backend` and `yarn format` in `frontend`.

When a handwritten file reaches about 300 lines, consider extracting a self-contained module or component during review.

## Run the API separately

Start all three processes in separate terminals from `backend/`. Set `DATABASE_URL` to an accessible PostgreSQL database for the room and music services. The default internal ports are 50051 for rooms, 50052 for games and 50053 for music.

```sh
cargo run --locked -p music-service
cargo run --locked -p game-service
cargo run --locked -p room-service
```

In another terminal, open the same directory, generate the Protobuf descriptor, and start Envoy with Docker Desktop.

```sh
protoc -I proto -I proto/vendor/googleapis \
  --include_imports --descriptor_set_out=gateway/proto.pb \
  proto/muzloto/game/v1/game.proto

docker run --rm -p 127.0.0.1:8080:8080 \
  -v "$PWD/gateway:/etc/envoy:ro" \
  envoyproxy/envoy:v1.40.2 -c /etc/envoy/envoy.yaml
```

Envoy connects to the service at `host.docker.internal:50051`. When the service is ready, `curl --fail http://127.0.0.1:8080/api/v1/game/health` returns `{"ready":true}`.

## Integration checks

To include the database integration tests, run `TEST_DATABASE_URL=... cargo test --workspace --locked -- --include-ignored` from `backend/` with a dedicated disposable database. They write test records and replace the catalogue.

With the local playlist ready, verify a complete match against the printed deck and restart the isolated test stack mid-game from the repository root.

```sh
export COMPOSE_PROJECT_NAME=muzloto-bingo MUZLOTO_FRONTEND_PORT=5174
docker compose up --build --wait
node tools/check_game.mjs --restart
docker compose down
```
