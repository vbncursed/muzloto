import { useEffect, useRef, useState } from "react";
import {
  loadSession,
  watchSession,
  getRoom,
  pollRoom,
  RoomError,
  type Room,
  type Session,
} from "@/entities/room";
import { notify } from "@/shared/ui/notifications";

function useRoomNotices(room: Room | undefined, initial: Room | undefined) {
  const previous = useRef(initial);
  useEffect(() => {
    const before = previous.current;
    previous.current = room;
    if (!before || !room) return;
    if (before.access !== room.access) {
      notify("success", room.access === "CLOSED" ? "Вход закрыт" : "Вход открыт");
    }
    if (before.hostId !== room.hostId && room.selfId === room.hostId) {
      notify("success", "Теперь вы ведущий");
    }
  }, [room]);
}

function subscribe(
  session: Session,
  receive: (room: Room) => void,
  fail: (error: unknown) => void,
) {
  const hidden = () => document.hidden;
  const poll = pollRoom({ read: () => getRoom(session.code, session), receive, fail, hidden });
  function resume() {
    if (!hidden()) void poll.refresh();
  }
  document.addEventListener("visibilitychange", resume);
  void poll.refresh();
  return {
    refresh: poll.refresh,
    stop() {
      poll.stop();
      document.removeEventListener("visibilitychange", resume);
    },
  };
}

export function useRoom(code: string, initial: Room | undefined, home: () => void) {
  const [session] = useState(() => loadSession(code));
  const [ended, setEnded] = useState(false);
  const [room, setRoom] = useState(initial);
  const [error, setError] = useState("");
  const refresh = useRef(() => {});
  useRoomNotices(room, initial);

  function receive(value: Room) {
    setRoom(value);
    setError("");
  }

  useEffect(() => {
    if (!session) return home();
    function stop(ended: boolean) {
      subscription.stop();
      if (ended) setEnded(true);
      else home();
    }
    function fail(reason: unknown) {
      if (reason instanceof RoomError && [401, 403, 404].includes(reason.status)) {
        stop(reason.reason === "ROOM_ENDED");
        if (reason.reason !== "ROOM_ENDED" && reason.reason !== "LEFT")
          notify("error", reason.message);
        return;
      }
      setError("Связь потеряна. Переподключаемся…");
    }
    const subscription = subscribe(session, receive, fail);
    refresh.current = subscription.refresh;
    const unsubscribe = watchSession(code, session.token, stop);
    return () => {
      unsubscribe();
      subscription.stop();
    };
  }, [code, home, session]);

  function update(value: Room) {
    receive(value);
    refresh.current();
  }
  return { room, error, session, ended, update };
}
