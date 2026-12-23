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
  const [copied, setCopied] = useState(false);
  const [id, setId] = useState("");
  async function open() {
    setBusy(true);
    setError("");
    setCopied(false);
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
      setCopied(true);
      setError("");
    } catch {
      setError("Не удалось скопировать. Сохраните код вручную.");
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
            Сохраните персональный код для возврата с другого устройства. Если вход закрыт,
            понадобится разрешение ведущего.
          </div>
          <div className={styles.secret}>
            <code>{draft.recoveryCode}</code>
            <button onClick={() => copy(draft.recoveryCode)}>
              {copied ? "Код скопирован" : "Скопировать код"}
            </button>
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
