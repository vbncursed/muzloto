// Exercise a disposable room via the same HTTP/JSON route used by the phones.
import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { readFile } from "node:fs/promises";
import { execFileSync } from "node:child_process";

const base = new URL("/api/v1/rooms", process.env.GAME_ORIGIN || "http://127.0.0.1:5174");
const deck = JSON.parse(
  await readFile(new URL("../backend/crates/game-api/src/cards.json", import.meta.url)),
);
const id = () => randomBytes(16).toString("hex");
function client() {
  const headers = {
    "content-type": "application/json",
    authorization: "Bearer " + id() + id(),
    "x-browser-id": id(),
  };
  return async (path, params, expected) => {
    const response = await fetch(base + path, {
      method: params ? "POST" : "GET",
      headers,
      body: params && JSON.stringify({ requestId: id(), ...params }),
    });
    const data = await response.json();
    if (expected) {
      assert(!response.ok);
      assert.equal(data.message, expected);
    } else assert(response.ok, JSON.stringify(data).slice(0, 150));
    return data;
  };
}

function won(card, drawn, round) {
  const marked = deck[card - 1].map((n) => drawn.includes(n));
  const indices = [0, 1, 2, 3, 4, 5];
  const row = indices.some((i) => marked.slice(i * 6, i * 6 + 6).every(Boolean));
  const col = indices.some((i) => indices.every((j) => marked[i + j * 6]));
  const diagonal = indices.every((i) => marked[i * 7]) || indices.every((i) => marked[5 + i * 5]);
  return row && (round < 2 || col) && (round < 3 || diagonal);
}

async function restart() {
  assert.equal(process.env.COMPOSE_PROJECT_NAME, "muzloto-bingo", "restart only the test project");
  assert.equal(base.host, "127.0.0.1:5174");
  execFileSync(
    "docker",
    ["compose", "restart", "postgres", "game-service", "music-service", "room-service"],
    { stdio: "inherit" },
  );
  for (let i = 0; i < 60; i++) {
    try {
      const r = await fetch(new URL("/api/v1/game/health", base));
      if (r.ok && (await r.json()).ready) return;
    } catch {}
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw Error("health did not recover");
}

const host = client(),
  first = client(),
  second = client();
const path = "/" + (await host("", { name: "Ведущий" })).code;
const read = async () => (await host(path)).game;
let game = await read();
async function play(who, action, card, expected) {
  const move = typeof action === "string" ? { action, card } : action;
  const cmd = { ...move, revision: game.revision ?? 0, requestId: id() };
  const result = await who(path + "/play", cmd, expected);
  if (!expected) {
    game = await read();
    assert.equal(game.revision, cmd.revision + 1);
    if (action === "DRAW" && game.drawn.length === 1) {
      assert.deepEqual((await who(path + "/play", cmd)).game.drawn, game.drawn);
    }
  }
  return result.game;
}

try {
  assert.equal(game.musicReady, true);
  await first(path + "/join", { name: "Зоя" });
  await second(path + "/join", { name: "Кирилл" });
  await play(host, "START", undefined, "NOT_READY");
  await play(host, "CARD", 1, "PLAYER_ONLY");
  assert.deepEqual((await play(first, "CARD", 1)).numbers, deck[0]);
  await play(second, "CARD", 1, "CARD_TAKEN");
  assert.deepEqual((await play(second, "CARD", 40)).numbers, deck[39]);
  await play(host, "START");
  assert.equal((await host(path)).access, "CLOSED");
  await client()(path + "/join", { name: "Лев" }, "JOIN_CLOSED");
  await host(path + "/host/home", {}, "GAME_ACTIVE");
  const clip = path + "/clips/" + game.nextTrack.number;
  assert.equal((await first(path)).game.nextTrack, undefined);
  assert.equal((await fetch(base + clip)).ok, false);
  const bytes = Buffer.from((await host(clip)).data, "base64");
  assert(bytes.length > 1000);
  assert.deepEqual(
    bytes,
    await readFile(new URL("../media/tracks/" + game.nextTrack.file, import.meta.url)),
  );
  await play(host, "DRAW");
  await play(host, "PAUSE");
  const saved = game;
  if (process.argv.includes("--restart")) await restart();
  assert.deepEqual(await read(), saved);
  await play(host, "RESUME");
  for (let turn = 0; turn < 94 && game.phase !== "FINISHED"; turn++) {
    const round = game.phase === "ROUND_OVER" ? game.round + 1 : game.round;
    const before = game.drawn;
    const advance = game.phase === "ROUND_OVER";
    const next = game.nextTrack?.number;
    await play(host, advance ? "ADVANCE" : "DRAW");
    assert.deepEqual(game.drawn, advance ? before : [...before, next]);
    assert.equal(new Set(game.drawn).size, game.drawn.length);
    const winners = [1, 40].filter((n) => won(n, game.drawn, round));
    if (winners.length) {
      assert.deepEqual(
        game.results[round - 1].winners.map((s) => s.card).sort((a, b) => a - b),
        winners,
      );
      assert.equal(game.phase, round === 3 ? "FINISHED" : "ROUND_OVER");
    } else assert.equal(game.phase, "PLAYING");
  }
  assert.equal(game.history[0].results.length, 3);
  assert.deepEqual(
    game.history[0].tracks.map((t) => t.number),
    game.drawn,
  );
  console.log("3 rounds checked against printed cards,", game.drawn.length, "unique tracks");
  await play(host, "RESET");
  assert.equal(game.history.length, 1);
  assert(game.seats.every((s) => s.card && !s.ready));
  await play(first, "CARD", 1);
  await play(second, "CARD", 2);
  await play(host, { action: "START", manual: true });
  assert(game.manual && !game.nextTrack);
  const preview = path + "/clips/90";
  assert.equal((await host(preview)).track.number, 90);
  assert.deepEqual(await read(), game);
  const draw = { action: "DRAW", trackNumber: 90 };
  await play(first, draw, undefined, "HOST_ONLY");
  await play(host, "DRAW", undefined, "INVALID_DRAW");
  await play(host, draw);
  await play(host, draw, undefined, "ALREADY_DRAWN");
  assert.deepEqual((await first(path)).game.drawn, [90]);
  await play(host, "FINISH");
  assert.deepEqual(game.history[1].drawn, [90]);
  assert.equal(game.history.length, 2);
  assert(game.history[1].aborted);
  console.log("New game, keep/change card, abort and history passed");
} finally {
  const state = await read();
  if (!["LOBBY", "FINISHED"].includes(state.phase)) {
    await host(path + "/play", { action: "FINISH", revision: state.revision });
  }
  await host(path + "/end", {});
}
