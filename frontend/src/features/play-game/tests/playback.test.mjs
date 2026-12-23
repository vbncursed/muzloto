import { test } from "node:test";
import assert from "node:assert/strict";
import { startTrack, clipProgress } from "../playback.ts";

test("only commit a new draw after its audio starts, stop if the server refuses", async () => {
  const events = [];
  const audio = {
    listen: async () => {
      events.push("play");
      return true;
    },
    stop: () => events.push("stop"),
  };
  await startTrack(audio, { number: 12 }, "src", async (action) => {
    events.push(action);
    return false;
  });
  assert.deepEqual(events, ["play", "DRAW", "stop"]);
});
test("unavailable or interrupted audio never consumes a draw", async () => {
  const audio = { listen: async () => false };
  const fail = () => assert.fail("unexpected draw");
  await startTrack(audio, { number: 5 }, undefined, fail);
  await startTrack(audio, { number: 5 }, "src", fail);
});
test("resume preserves progress and pauses after a failed command", async () => {
  const events = [];
  const audio = {
    listen: async (_, __, resume) => {
      events.push(resume);
      return true;
    },
    pause: () => events.push("pause"),
  };
  await startTrack(
    audio,
    { number: 2 },
    "src",
    async (action) => {
      events.push(action);
      return false;
    },
    true,
  );
  assert.deepEqual(events, [true, "RESUME", "pause"]);
});
test("progress is bounded by the excerpt and respects its starting offset", () => {
  const track = { startSeconds: 8, durationSeconds: 10 };
  assert.equal(clipProgress(track, 0), 0);
  assert.equal(clipProgress(track, 11), 3);
  assert.equal(clipProgress(track, 30), 10);
  assert.equal(clipProgress({ durationSeconds: 5 }, 2), 2);
});
test("restart rewinds to the excerpt, resume only rewinds ended audio", async () => {
  const { positionClip } = await import("../playback.ts");
  const clip = { currentTime: 9, ended: false };
  positionClip(clip, { startSeconds: 4 }, true);
  assert.equal(clip.currentTime, 9);
  positionClip(clip, { startSeconds: 4 }, false);
  assert.equal(clip.currentTime, 4);
  clip.ended = true;
  positionClip(clip, {}, true);
  assert.equal(clip.currentTime, 0);
});
