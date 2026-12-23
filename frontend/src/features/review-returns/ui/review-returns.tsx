import { useState } from "react";
import {
  decideReturn,
  message,
  type Session,
  type PendingReturn,
  type Room,
} from "@/entities/room";
import styles from "./review-returns.module.css";

export function ReviewReturns({
  session,
  requests,
  update,
}: {
  session: Session;
  requests: PendingReturn[];
  update: (room: Room) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  async function decide(id: string, approve: boolean) {
    setBusy(true);
    setError("");
    try {
      update(await decideReturn(session, id, approve ? "APPROVE" : "DECLINE"));
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <section className={styles.queue} aria-label="Заявки на возврат">
      <strong>Заявки на возврат · {requests.length}</strong>
      {requests.map((r) => (
        <div key={r.id} className={styles.entry}>
          <div>
            {r.name}{" "}
            <small>
              {new Date(Number(r.createdAt)).toLocaleTimeString("ru-RU")} · {r.id.slice(0, 4)}
            </small>
          </div>
          <button disabled={busy} onClick={() => decide(r.id, true)}>
            Разрешить
          </button>
          <button disabled={busy} onClick={() => decide(r.id, false)}>
            Отклонить
          </button>
        </div>
      ))}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
