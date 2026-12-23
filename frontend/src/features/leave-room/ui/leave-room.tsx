import { useState } from "react";
import {
  commandId,
  leaveRoom,
  prepareLeave,
  hostHome,
  message,
  type Session,
  type Draft,
} from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import { notify } from "@/shared/ui/notifications";
import { copyText } from "@/shared/ui/copy-text";
import styles from "@/shared/ui/room-actions.module.css";

export function LeaveRoom({
  session,
  host = false,
  home,
  dismiss,
}: {
  dismiss: () => void;
  host?: boolean;
  session: Session;
  home: () => void;
}) {
  const [draft, setDraft] = useState<Draft>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [id, setId] = useState("");
  async function open() {
    setBusy(true);
    setError("");
    const requestId = commandId();
    setId(requestId);
    try {
      const result = await (host ? hostHome : prepareLeave)(session, requestId);
      if (!result) return home();
      setDraft(result);
      dismiss();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }
  async function confirm(value: Draft) {
    setBusy(true);
    setError("");
    try {
      await leaveRoom(session, value.leaveId, id);
      home();
    } catch (e) {
      setError(message(e));
      setBusy(false);
    }
  }
  async function copy(value: string) {
    try {
      await copyText(value);
      notify("success", "Код скопирован");
    } catch {
      notify("error", "Не удалось скопировать. Сохраните код вручную.");
    }
  }
  function cancel() {
    setDraft(undefined);
    setError("");
  }
  return (
    <>
      <button className={host ? undefined : styles.secondary} disabled={busy} onClick={open}>
        {host ? "На главную" : "Выйти из комнаты"}
      </button>
      {!draft && error && <p role="alert">{error}</p>}
      {draft && (
        <Dialog title="Выйти из комнаты?" busy={busy} onClose={cancel}>
          <div className={styles.hint}>
            {draft.successor && (
              <p>
                Новым ведущим станет <strong>{draft.successor.name}</strong>.
              </p>
            )}
            Комната {session.code}. На главной выберите «Восстановить участие» и введите прежнее
            имя. На другом устройстве понадобится ещё и персональный код.
          </div>
          <div className={styles.secret}>
            <span>Персональный код</span>
            <code>{draft.recoveryCode}</code>
            <button onClick={() => copy(draft.recoveryCode)}>Скопировать код</button>
          </div>
          {error && <p role="alert">{error}</p>}
          <button className={styles.danger} disabled={busy} onClick={() => confirm(draft)}>
            Подтвердить выход
          </button>
          <button disabled={busy} onClick={cancel}>
            Отмена
          </button>
        </Dialog>
      )}
    </>
  );
}
