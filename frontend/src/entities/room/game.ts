import { request } from "./api";
import { commandId, type Session } from "./lifecycle";

export type Phase = "LOBBY" | "PLAYING" | "PAUSED" | "ROUND_OVER" | "FINISHED";
export type GameAction =
  | "CARD"
  | "START"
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
    action,
    card,
    revision: game.revision ?? 0,
  });
}

export async function clipSource(session: Session, number: number) {
  const { data } = await request<{ data: string }>(
    "/" + session.code + "/clips/" + number,
    session.token,
  );
  if (!data) throw new Error("Missing clip");
  return "data:audio/mpeg;base64," + data;
}
