# Музлото

Музыкальное лото с мобильным интерфейсом в стиле рабочего стола. Игроки слушают музыку и отмечают песни в своих карточках.

Сейчас проект содержит стартовый экран и первый gRPC-сервис с проверкой готовности.

## Структура

| Каталог | Назначение |
| --- | --- |
| `backend/services/game-service` | Первый микросервис на Rust, Tokio и Tonic |
| `backend/crates/game-api` | Rust-клиент и серверные интерфейсы, генерируемые из Protobuf |
| `backend/proto` | Версионируемые gRPC-контракты |
| `backend/gateway` | Envoy для преобразования HTTP/JSON в gRPC и обратно |
| `frontend` | React, Vite, TypeScript, Yarn, Oxlint и Oxfmt |

Сервисы общаются по gRPC. Браузер обращается к `/api/` по HTTP с JSON. Envoy находит нужный RPC по аннотации `google.api.http` в `.proto`. На фронтенде `src/app` запускает приложение и подключает глобальные стили, а `src/pages/home` содержит стартовую страницу и её публичный экспорт.

## Запуск через Docker Compose

Из корня проекта запусти фронтенд, Envoy и gRPC-сервис одной командой.

```sh
docker compose up --build --wait
```

Фронтенд доступен на `http://127.0.0.1:5173`. Compose проверяет готовность всей цепочки запросом к API через Vite. Protobuf-дескриптор для Envoy создаётся при сборке образа.

```sh
curl --fail http://127.0.0.1:5173/api/v1/game/health
```

Ожидаемый ответ — `{"ready":true}`. Если порт занят, выбери другой через `MUZLOTO_FRONTEND_PORT=5174 docker compose up --build --wait`. Для остановки используй `docker compose down`.

## Проверки

Для бэкенда нужны Rust через `rustup` и компилятор Protobuf `protoc` в `PATH`. Версия Rust закреплена в `backend/rust-toolchain.toml`.

```sh
cd backend
cargo check --workspace --locked
cargo fmt --all --check
```

Команды фронтенда из корня проекта.

```sh
cd frontend
yarn install --immutable
yarn lint
yarn format:check
yarn typecheck
yarn dev
```

`yarn build` собирает фронтенд для публикации. Vite в режиме разработки проксирует `/api/` на `127.0.0.1:8080`.

### Стиль кода

Целевая ширина строки составляет 100 символов. Отступы составляют 4 пробела в Rust и 2 во фронтенде, Protobuf, YAML и JSON. Настройки редактора хранятся в `.editorconfig`. Для автоформатирования используй `cargo fmt --all` в `backend` и `yarn format` в `frontend`.

Если рукописный файл вырастает примерно до 300 строк, проверь, можно ли выделить самостоятельный модуль или компонент. Размер файла служит ориентиром для ревью.

## Запуск API по отдельности

Запусти gRPC-сервис из каталога `backend`.

```sh
cargo run --locked -p game-service
```

В другом терминале из того же каталога собери Protobuf-дескриптор и запусти Envoy через Docker Desktop.

```sh
protoc -I proto -I proto/vendor/googleapis \
  --include_imports --descriptor_set_out=gateway/proto.pb \
  proto/muzloto/game/v1/game.proto

docker run --rm -p 127.0.0.1:8080:8080 \
  -v "$PWD/gateway:/etc/envoy:ro" \
  envoyproxy/envoy:v1.40.2 -c /etc/envoy/envoy.yaml
```

`curl --fail http://127.0.0.1:8080/api/v1/game/health` возвращает `{"ready":true}` при работающем сервисе. Envoy обращается к нему по `host.docker.internal:50051`.
