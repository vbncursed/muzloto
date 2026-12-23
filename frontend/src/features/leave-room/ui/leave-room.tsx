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

interface Props {
  dismiss: () => void;
  host?: boolean;
  session: Session;
  home: () => void;
}
function useLeave({ session, host, home, dismiss }: Props) {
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
  function cancel() {
    setDraft(undefined);
    setError("");
  }
  return { draft, busy, error, cancel, open, confirm };
}
async function copy(value: string) {
  try {
    await copyText(value);
    notify("success", "Код скопирован");
  } catch {
    notify("error", "Не удалось скопировать. Сохраните код вручную.");
  }
}

export function LeaveRoom(props: Props) {
  const { host, session } = props;
  const { draft, busy, error, cancel, open, confirm } = useLeave(props);
  return (
    <>
      <button className={host ? undefined : styles.secondary} disabled={busy} onClick={open}>
        {host ? "На главную" : "Выйти из комнаты"}
      </button>
      {draft ? (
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
      ) : (
        error && <p role="alert">{error}</p>
      )}
    </>
  );
}
