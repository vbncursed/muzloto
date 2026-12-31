import type { GameView, Room, Seat } from "@/entities/room";

function mySeat(room: Room) {
  return room.game.seats?.find((seat) => seat.playerId === room.selfId);
}

function currentSeat(before: Room, after: Room) {
  if (
    before.code === after.code &&
    after.game.phase === "LOBBY" &&
    before.game.matchNumber === after.game.matchNumber &&
    before.selfId === after.selfId
  )
    return mySeat(after);
}

function stale(error: unknown) {
  return error instanceof Error && "reason" in error && error.reason === "STALE_GAME";
}

function unchanged(initial: Seat | undefined, seat: Seat) {
  return initial && initial.card === seat.card && initial.ready === seat.ready;
}

// A different player can advance the shared revision while we confirm our card.
export async function confirmCard(
  room: Room,
  card: number,
  submit: (game: GameView) => Promise<Room>,
  refresh: () => Promise<Room>,
) {
  const initial = mySeat(room);
  let game = room.game;
  for (let attempt = 1; ; attempt++) {
    try {
      return await submit(game);
    } catch (error) {
      if (!stale(error)) throw error;
      const latest = await refresh();
      const seat = currentSeat(room, latest);
      if (!seat) throw error;
      if (seat.ready && seat.card === card) return latest;
      if (attempt === 4 || !unchanged(initial, seat)) throw error;
      game = latest.game;
    }
  }
}
