import type { MatchRecord, Seat } from "./game";

const positions = Array.from({ length: 6 }, (_, i) => i);
const rows = positions.map((i) => positions.map((j) => i * 6 + j));
const columns = positions.map((i) => positions.map((j) => j * 6 + i));
const diagonals = [positions.map((i) => i * 7), positions.map((i) => 5 + i * 5)];

export function winningCells(numbers: number[], drawn: number[], round: number) {
  const marked = new Set(drawn);
  const completed = new Set<number>();
  for (const group of [rows, columns, diagonals].slice(0, round)) {
    for (const line of group) {
      if (line.every((index) => marked.has(numbers[index]))) {
        for (const index of line) completed.add(numbers[index]);
      }
    }
  }
  return completed;
}

interface Standing {
  playerId: string;
  name: string;
  games: number;
  wins: number;
}

export function standings(history: MatchRecord[]) {
  const table = new Map<string, Standing>();
  for (const match of history) {
    for (const { playerId, name } of match.players) {
      const standing = table.get(playerId) ?? { playerId, name, games: 0, wins: 0 };
      standing.name = name;
      standing.games++;
      table.set(playerId, standing);
    }
    for (const result of match.results ?? []) {
      for (const { playerId } of result.winners) {
        const standing = table.get(playerId);
        if (standing) standing.wins++;
      }
    }
  }
  return [...table.values()].sort((a, b) => b.wins - a.wins || a.name.localeCompare(b.name, "ru"));
}

export function canStart(seats: Seat[], musicReady = false) {
  return musicReady && seats.length >= 2 && seats.every((seat) => seat.ready && seat.card);
}
