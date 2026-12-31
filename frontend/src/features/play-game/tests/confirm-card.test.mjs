import { test } from "node:test";
import assert from "node:assert/strict";
import { confirmCard } from "../confirm-card.ts";

function room(revision, card = 40, ready = false) {
  return {
    code: "123456",
    selfId: "me",
    game: { phase: "LOBBY", matchNumber: 2, revision, seats: [{ playerId: "me", card, ready }] },
  };
}
const stale = Object.assign(new Error("conflict"), { reason: "STALE_GAME" });

test("one click keeps the card despite other players confirming simultaneously", async () => {
  const revisions = [];
  const latest = room(7);
  const accepted = room(8, 40, true);
  const result = await confirmCard(
    room(6),
    40,
    async (game) => {
      revisions.push(game.revision);
      if (game.revision === 6) throw stale;
      return accepted;
    },
    async () => latest,
  );
  assert.deepEqual(revisions, [6, 7]);
  assert.equal(result, accepted);
});

test("never replay a choice across matches, players, phases or a changed selection", async () => {
  const reset = room(9);
  reset.game.matchNumber++;
  const active = room(10);
  active.game.phase = "PLAYING";
  const missing = room(7);
  delete missing.game.seats;
  const other = room(7);
  other.selfId = other.game.seats[0].playerId = "other";
  for (const latest of [
    reset,
    active,
    missing,
    room(8, 4, true),
    room(9, 40, true),
    other,
    room(7, 4),
    { ...room(7), code: "111111" },
  ]) {
    let calls = 0;
    await assert.rejects(
      confirmCard(
        room(6),
        3,
        async () => {
          assert.ok(++calls <= 4);
          throw stale;
        },
        async () => latest,
      ),
      stale,
    );
    assert.equal(calls, 1);
  }
});

test("already accepted card is success and taken cards remain errors", async () => {
  const latest = room(8, 40, true);
  assert.equal(
    await confirmCard(
      room(6),
      40,
      async () => {
        throw stale;
      },
      async () => latest,
    ),
    latest,
  );
  const taken = Object.assign(new Error("unavailable"), { reason: "CARD_TAKEN" });
  await assert.rejects(
    confirmCard(
      room(6),
      5,
      async () => {
        throw taken;
      },
      async () => assert.fail(),
    ),
    taken,
  );
});

test("repeated conflicts are bounded", async () => {
  let calls = 0;
  await assert.rejects(
    confirmCard(
      room(1),
      5,
      async () => {
        assert.ok(++calls <= 4);
        throw stale;
      },
      async () => room(calls + 1),
    ),
    stale,
  );
  assert.equal(calls, 4);
});
