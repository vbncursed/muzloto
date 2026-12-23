import { test } from "node:test";
import assert from "node:assert/strict";
import { winningCells, standings, canStart } from "../rules.ts";

const numbers = Array.from({ length: 36 }, (_, index) => index + 1);
const row = numbers.slice(6, 12);
const column = [2, 8, 14, 20, 26, 32];
const left = [1, 8, 15, 22, 29, 36];
const right = [6, 11, 16, 21, 26, 31];
const sorted = (set) => [...set].sort((a, b) => a - b);
test("only completed lines for the active round are decorated", () => {
  assert.equal(winningCells(numbers, row.slice(1), 1).size, 0);
  assert.deepEqual(sorted(winningCells(numbers, [...column, ...row], 1)), row);
  assert.deepEqual(
    sorted(winningCells(numbers, [...column, ...row, ...left], 2)),
    sorted(new Set([...column, ...row])),
  );
  for (const diagonal of [left, right]) {
    const winners = new Set([...row, ...column, ...diagonal]);
    assert.deepEqual(sorted(winningCells(numbers, [...winners], 3)), sorted(winners));
  }
  assert.equal(winningCells([], [], 1).size, 0);
});
test("stats use player IDs and count tied winners, renamed and absent participants", () => {
  const a = { playerId: "a", name: "Саша" },
    b = { playerId: "b", name: "Саша" };
  const history = [
    { players: [a, b], results: [{ winners: [a, b] }, { winners: [a] }] },
    { players: [{ ...a, name: "Александр" }], aborted: true },
  ];
  assert.deepEqual(standings(history), [
    { playerId: "a", name: "Александр", games: 2, wins: 2 },
    { playerId: "b", name: "Саша", games: 1, wins: 1 },
  ]);
  assert.deepEqual(standings([]), []);
});
test("start requires all players to confirm their cards, music and at least two participants", () => {
  const a = { ready: true, card: 1 },
    b = { ready: true, card: 2 };
  assert.equal(canStart([a, b], true), true);
  assert.equal(canStart([a], true), false);
  assert.equal(canStart([a, b], false), false);
  assert.equal(canStart([a, { card: 2 }], true), false);
  assert.equal(canStart([], true), false);
});
test("leaderboard sorts wins first, breaking ties alphabetically", () => {
  const players = [
    { playerId: "b", name: "Борис" },
    { playerId: "a", name: "Анна" },
    { playerId: "c", name: "Яна" },
  ];
  const ranks = standings([{ players, results: [{ winners: [players[2]] }] }]);
  assert.deepEqual(
    ranks.map((p) => p.name),
    ["Яна", "Анна", "Борис"],
  );
});
test("missing music readiness never starts a match", () => {
  assert.equal(
    canStart([
      { ready: true, card: 1 },
      { ready: true, card: 2 },
    ]),
    false,
  );
});
test("results with no winners count participation and ignore unregistered winners", () => {
  const players = [{ playerId: "b", name: "Кира" }];
  const unknown = { playerId: "q", name: "Андрей" };
  assert.deepEqual(standings([{ players }, { players, results: [{ winners: [unknown] }] }]), [
    { playerId: "b", name: "Кира", games: 2, wins: 0 },
  ]);
});
