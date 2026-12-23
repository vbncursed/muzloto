import { useRef, useState } from "react";
import {
  getRoom,
  message,
  play,
  RoomError,
  type GameAction,
  type Room,
  type Session,
} from "@/entities/room";
import { notify } from "@/shared/ui/notifications";

export function usePlay(room: Room, session: Session, update: (value: Room) => void) {
  const [busy, setBusy] = useState(false);
  const lock = useRef(false);
  async function send(action: GameAction, card?: number) {
    if (lock.current) return false;
    lock.current = true;
    setBusy(true);
    try {
      const latest = await play(session, room.game, action, card);
      update(latest);
      return true;
    } catch (e) {
      notify("error", message(e));
      if (e instanceof RoomError && e.reason === "STALE_GAME") {
        const latest = await getRoom(session.code, session).catch(() => null);
        if (latest) update(latest);
      }
      return false;
    } finally {
      lock.current = false;
      setBusy(false);
    }
  }
  return {
    session,
    game: room.game,
    host: room.selfId === room.hostId,
    self: room.selfId,
    busy,
    send,
  };
}
export type Table = ReturnType<typeof usePlay>;
