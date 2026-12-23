import { test } from "node:test";
import assert from "node:assert/strict";
import { pollRoom } from "../poll.ts";

function setup(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const requests = [];
  const updates = [];
  const failures = [];
  let hidden = false;
  const poll = pollRoom({
    read() {
      const request = Promise.withResolvers();
      requests.push(request);
      return request.promise;
    },
    hidden: () => hidden,
    receive: (room) => updates.push(room),
    fail: (error) => failures.push(error),
  });
  t.after(poll.stop);
  return {
    ...poll,
    requests,
    updates,
    failures,
    hide: () => {
      hidden = true;
    },
  };
}

test("only the latest read can update the room or schedule the next poll", async (t) => {
  const { refresh, requests, updates, failures, stop } = setup(t);
  const old = refresh();
  const next = refresh();
  const latest = refresh();
  const room = { game: { phase: "PLAYING" } };
  requests[2].resolve(room);
  requests[1].reject(new Error("stale"));
  requests[0].resolve({ game: { phase: "LOBBY" } });
  await Promise.all([old, next, latest]);
  assert.deepEqual(updates, [room]);
  assert.deepEqual(failures, []);
  t.mock.timers.tick(749);
  assert.equal(requests.length, 3);
  t.mock.timers.tick(1);
  assert.equal(requests.length, 4);
  stop();
  requests[3].resolve(room);
  await Promise.resolve();
  await refresh();
  assert.equal(requests.length, 4);
  assert.equal(updates.length, 1);
});

test("lobby retries after errors and slows down when hidden", async (t) => {
  const { refresh, requests, failures, hide } = setup(t);
  const pending = refresh();
  requests[0].reject("offline");
  await pending;
  assert.deepEqual(failures, ["offline"]);
  t.mock.timers.tick(1499);
  assert.equal(requests.length, 1);
  t.mock.timers.tick(1);
  hide();
  requests[1].resolve({ game: { phase: "LOBBY" } });
  await Promise.resolve();
  t.mock.timers.tick(4999);
  assert.equal(requests.length, 2);
  t.mock.timers.tick(1);
  assert.equal(requests.length, 3);
});
