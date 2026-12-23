import { useState } from "react";
import {
  commandId,
  endRoom,
  message,
  setRoomAccess,
  type Room,
  type Session,
} from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import styles from "@/shared/ui/room-actions.module.css";

interface Props {
  dismiss: () => void;
  room: Room;
  session: Session;
  update: (room: Room) => void;
  home: () => void;
}

export function ManageRoom({ room, session, update, home, dismiss }: Props) {
  const [endId, setEndId] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const closed = room.access === "CLOSED";
  const nextAccess = closed ? "OPEN" : "CLOSED";
  async function change() {
    setBusy(true);
    setError("");
    try {
      update(await setRoomAccess(session, nextAccess, commandId()));
      dismiss();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }
  async function finish() {
    setBusy(true);
    setError("");
    try {
      await endRoom(session, endId);
      home();
    } catch (e) {
      setError(message(e));
      setBusy(false);
    }
  }
  function cancel() {
    setEndId("");
    setError("");
  }
  const alert = error && <p role="alert">{error}</p>;
  return (
    <>
      {room.game.phase === "LOBBY" && (
        <button disabled={busy} onClick={change}>
          {closed ? "Открыть вход" : "Закрыть вход"}
        </button>
      )}
      <button
        className={styles.secondary}
        disabled={busy}
        onClick={() => {
          setError("");
          dismiss();
          setEndId(commandId());
        }}
      >
        Завершить комнату
      </button>
      {!endId && alert}
      {endId && (
        <Dialog title="Завершить комнату?" busy={busy} onClose={cancel}>
          <div className={styles.hint}>
            Все игроки покинут комнату. Заявки и коды восстановления перестанут действовать.
            Отменить это действие нельзя.
          </div>
          <button disabled={busy} onClick={cancel}>
            Отмена
          </button>
          <button className={styles.danger} disabled={busy} onClick={finish}>
            Завершить для всех
          </button>
          {alert}
        </Dialog>
      )}
    </>
  );
}
