import { useState, useEffect, type SubmitEvent } from "react";
import {
  clearReturn,
  savedReturn,
  pendingRestoreName,
  requestReturn,
  returnStatus,
  restore,
  message,
  RoomError,
  type ReturnStatus,
  type Room,
} from "@/entities/room";
import styles from "@/shared/ui/ticket.module.css";

interface Props {
  code: string;
  closed: boolean;
  onEnter: (room: Room) => void;
  reload: () => void;
}
export function RestorePlayer({ code, closed, onEnter, reload }: Props) {
  const [ticket, setTicket] = useState(() => savedReturn(code));
  const [status, setStatus] = useState<ReturnStatus>();
  const [error, setError] = useState("");
  const [pending, setPending] = useState(false);
  const [retryName, setRetryName] = useState(() =>
    ticket ? pendingRestoreName(code, ticket) : undefined,
  );

  useEffect(() => {
    if (!ticket || retryName) return;
    let active = true;
    let timer: number;
    async function check() {
      if (!ticket) return;
      try {
        const result = await returnStatus(code, ticket);
        if (!active) return;
        setStatus(result);
        setError("");
        if (result.state === "DECLINED") {
          clearReturn(code, ticket.id);
          return;
        }
      } catch (e) {
        if (!active) return;
        if (e instanceof RoomError && [401, 403, 404].includes(e.status)) {
          clearReturn(code, ticket.id);
          reload();
          return;
        }
        setError(message(e));
      }
      timer = window.setTimeout(check, 3000);
    }
    void check();
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [ticket, code, reload, retryName]);

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending) return;
    const data = new FormData(event.currentTarget);
    const name =
      retryName ?? String(data.get(ticket ? "newName" : "previous") ?? ticket?.name ?? "").trim();
    if (!name) return setError("Введите имя.");
    setPending(true);
    setError("");
    try {
      if (ticket) {
        setRetryName(name);
        onEnter(await restore(code, ticket, name));
      } else {
        const result = await requestReturn(code, name, String(data.get("recovery") ?? "").trim());
        setStatus(result.status);
        setTicket(result.ticket);
      }
    } catch (e) {
      setError(message(e));
      if (e instanceof RoomError && e.status < 500) {
        setRetryName(undefined);
        if (e.reason === "NAME_TAKEN" && status) setStatus({ ...status, nameTaken: true });
        if (e.reason === "RETURN_EXPIRED" && ticket) {
          clearReturn(code, ticket.id);
          reload();
        }
      }
    } finally {
      setPending(false);
    }
  }

  return (
    <form className={styles.body} onSubmit={submit}>
      {!ticket ? (
        <>
          <strong>Восстановить участие · {code}</strong>
          <label>
            Прежнее имя
            <input name="previous" required maxLength={24} autoComplete="nickname" />
          </label>
          <label>
            Персональный код
            <input
              name="recovery"
              placeholder="Только на другом устройстве"
              autoComplete="off"
              maxLength={12}
              autoCapitalize="characters"
            />
          </label>
          <button className={styles.action} disabled={pending}>
            {closed ? "Запросить вход" : "Продолжить"}
          </button>
        </>
      ) : retryName ? (
        <>
          <strong>Возвращаемся в комнату · {retryName}</strong>
          <button disabled={pending} className={styles.action}>
            Вернуться в комнату
          </button>
        </>
      ) : !status ? (
        <strong>Проверяем заявку…</strong>
      ) : status.state === "PENDING" ? (
        <>
          <strong>Заявка отправлена</strong>
          <div>Ждём решения ведущего. Страница обновится автоматически.</div>
        </>
      ) : status.state === "DECLINED" ? (
        <>
          <strong>Ведущий отклонил заявку</strong>
          <button type="button" onClick={reload}>
            Назад
          </button>
        </>
      ) : (
        <>
          <strong>{closed ? "Вход разрешён" : "Участие подтверждено"}</strong>
          {status.nameTaken ? (
            <label>
              Имя «{ticket.name}» занято. Выберите другое
              <input name="newName" required maxLength={24} />
            </label>
          ) : (
            <div>Ваше имя — {ticket.name}</div>
          )}
          <button disabled={pending} className={styles.action}>
            Вернуться в комнату
          </button>
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </form>
  );
}
