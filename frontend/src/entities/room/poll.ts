import type { Room } from "./api";

interface Observer {
  read: () => Promise<Room>;
  receive: (room: Room) => void;
  fail: (error: unknown) => void;
  hidden: () => boolean;
}

export function pollRoom({ read, receive, fail, hidden }: Observer) {
  let timer: ReturnType<typeof setTimeout>;
  let delay = 1500;
  let pending: Promise<Room> | undefined;
  let stopped = false;

  function stop() {
    stopped = true;
    pending = undefined;
    clearTimeout(timer);
  }

  async function refresh() {
    if (stopped) return;
    clearTimeout(timer);
    const request = read();
    pending = request;
    try {
      const room = await request;
      if (request !== pending) return;
      delay = room.game.phase === "PLAYING" ? 750 : 1500;
      receive(room);
    } catch (error) {
      if (request === pending) fail(error);
    } finally {
      if (request === pending) timer = setTimeout(refresh, hidden() ? 5000 : delay);
    }
  }

  return { refresh, stop };
}
