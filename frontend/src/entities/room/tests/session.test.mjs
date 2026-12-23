import { test, beforeEach } from "node:test";
import assert from "node:assert/strict";
import {
  attempt,
  attemptName,
  browserId,
  clearAttempt,
  forgetSession,
  lastRoom,
  loadSession,
  saveSession,
  departedRoom,
  recordDeparture,
  watchSession,
} from "../session.ts";

function storage() {
  const values = new Map();
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => values.set(key, value),
    removeItem: (key) => values.delete(key),
  };
}
beforeEach(() => {
  for (const name of ["localStorage", "sessionStorage"]) {
    Object.defineProperty(globalThis, name, { configurable: true, value: storage() });
  }
});
const code = "123456";

test("retry keeps the same credentials only for the same room and player", () => {
  const first = attempt(code, "Анна:А");
  assert.deepEqual(attempt(code, "Анна:А"), first);
  assert.equal(attemptName(code), "Анна:А");
  assert.equal(attemptName("123455"), undefined);
  assert.notEqual(attempt(code, "Анна").token, first.token);
  clearAttempt(first.token);
  assert.equal(attemptName(code), "Анна");
  assert.equal(browserId(), browserId());
});

test("late leave cannot clear a newer session and a successful return clears departure", () => {
  saveSession(code, "old");
  saveSession(code, "new");
  recordDeparture(code, "old");
  forgetSession(code, "old", true);
  assert.equal(loadSession(code).token, "new");
  assert.equal(lastRoom(), code);
  recordDeparture(code, "new");
  assert.equal(departedRoom(), code);
  assert.equal(lastRoom(), null);
  saveSession(code, "back");
  assert.equal(departedRoom(), null);
  forgetSession(code, "back", true);
  assert.equal(loadSession(code), null);
});

test("other tabs only react to the matching active session", () => {
  globalThis.window = new EventTarget();
  const changes = [];
  const stop = watchSession(code, "old", (ended) => changes.push(ended));
  const change = (key, oldValue, newValue) =>
    window.dispatchEvent(Object.assign(new Event("storage"), { key, oldValue, newValue }));
  const key = "muzloto.session." + code;
  change(key + "9", "old", null);
  change(key, "another", null);
  change(key, "old", "old");
  change(key, "old", "ENDED");
  change(key, "old", null);
  stop();
  change(key, "old", null);
  assert.deepEqual(changes, [true, false]);
});
