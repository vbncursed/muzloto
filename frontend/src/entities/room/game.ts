import { request } from "./api";
import { commandId, type Session } from "./lifecycle";

export type Phase = "LOBBY" | "PLAYING" | "PAUSED" | "ROUND_OVER" | "FINISHED";
export type GameAction =
  | "CARD"
  | { action: "START"; manual: boolean }
  | { action: "DRAW"; trackNumber: number }
  | "DRAW"
  | "PAUSE"
  | "RESUME"
  | "ADVANCE"
  | "FINISH"
  | "RESET";

export interface Seat {
  playerId: string;
  name: string;
  card?: number;
  ready?: boolean;
}
export interface Track {
  number: number;
  artist: string;
  title: string;
  file: string;
  startSeconds?: number;
  durationSeconds: number;
}
export interface RoundResult {
  round: number;
  winners: Seat[];
}
export interface MatchRecord {
  matchNumber: number;
  durationSeconds?: number;
  players: Seat[];
  results?: RoundResult[];
  drawn?: number[];
  aborted?: boolean;
  tracks?: Track[];
}
export interface GameView {
  phase: Phase;
  manual?: boolean;
  revision?: number;
  round?: number;
  seats?: Seat[];
  numbers?: number[];
  drawn?: number[];
  results?: RoundResult[];
  history?: MatchRecord[];
  musicReady?: boolean;
  currentTrack?: Track;
  nextTrack?: Track;
  matchNumber: number;
}
export function play(session: Session, game: GameView, action: GameAction, card?: number) {
  return request("/" + session.code + "/play", session.token, {
    requestId: commandId(),
    ...(typeof action === "string" ? { action, card } : action),
    revision: game.revision ?? 0,
  });
}

export async function clipSource(session: Session, number: number) {
  const { data, track } = await request<{ data: string; track: Track }>(
    "/" + session.code + "/clips/" + number,
    session.token,
  );
  if (!data || track?.number !== number) throw new Error("Missing clip");
  return { track, src: "data:audio/mpeg;base64," + data };
}
