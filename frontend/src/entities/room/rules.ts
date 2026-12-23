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

function countMatch(table: Map<string, Standing>, { players, results = [] }: MatchRecord) {
  for (const { playerId, name } of players) {
    const standing = table.get(playerId);
    if (standing) {
      standing.name = name;
      standing.games++;
    } else table.set(playerId, { playerId, name, games: 1, wins: 0 });
  }
  for (const { winners } of results) {
    for (const { playerId } of winners) {
      const standing = table.get(playerId);
      if (standing) standing.wins++;
    }
  }
}

export function standings(history: MatchRecord[]) {
  const table = new Map<string, Standing>();
  for (const match of history) countMatch(table, match);
  return [...table.values()].sort((a, b) => b.wins - a.wins || a.name.localeCompare(b.name, "ru"));
}

export function canStart(seats: Seat[], musicReady = false) {
  return musicReady && seats.length >= 2 && seats.every((seat) => seat.ready && seat.card);
}
