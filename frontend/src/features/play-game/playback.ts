import type { Track } from "@/entities/room";
import type { Table } from "./use-play";

export function clipProgress({ startSeconds = 0, durationSeconds }: Track, time: number) {
  const seconds = time - startSeconds;
  return Math.max(0, Math.min(seconds, durationSeconds));
}

interface Playback {
  listen: (track: Track, src: string, resume: boolean) => Promise<boolean>;
  pause: () => void;
  stop: () => void;
}

export async function startTrack(
  audio: Playback,
  track: Track,
  source: string | undefined,
  send: Table["send"],
  resume = false,
) {
  if (!source || !(await audio.listen(track, source, resume))) return;
  if (await send(resume ? "RESUME" : "DRAW")) return;
  if (resume) audio.pause();
  else audio.stop();
}

export function positionClip(clip: HTMLAudioElement, { startSeconds = 0 }: Track, resume: boolean) {
  if (!resume || clip.ended) clip.currentTime = startSeconds;
}

export function barrelNumber(input: string) {
  if (!/^\d{1,2}$/.test(input)) return;
  const number = Number(input);
  return number >= 1 && number <= 90 ? number : undefined;
}

export function canConfirm(
  number: number | undefined,
  started: number | undefined,
  drawn: number[],
) {
  return number !== undefined && number === started && !drawn.includes(number);
}
