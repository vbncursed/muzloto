import { useRef, useState } from "react";
import {
  getRoom,
  message,
  play,
  RoomError,
  type GameAction,
  type GameView,
  type Room,
  type Session,
} from "@/entities/room";
import { confirmCard } from "./confirm-card";
import { notify } from "@/shared/ui/notifications";

function dispatch(room: Room, session: Session, action: GameAction, card?: number) {
  const submit = (game: GameView) => play(session, game, action, card);
  if (action !== "CARD" || card === undefined) return submit(room.game);
  return confirmCard(room, card, submit, () => getRoom(room.code, session));
}

export function usePlay(room: Room, session: Session, update: (value: Room) => void) {
  const [busy, setBusy] = useState(false);
  const lock = useRef(false);
  async function send(action: GameAction, card?: number) {
    if (lock.current) return false;
    lock.current = true;
    setBusy(true);
    try {
      const latest = await dispatch(room, session, action, card);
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
