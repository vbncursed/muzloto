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
  type TicketData,
  type Room,
} from "@/entities/room";
import styles from "@/shared/ui/ticket.module.css";

interface Props {
  code: string;
  closed: boolean;
  onEnter: (room: Room) => void;
  reload: () => void;
}
function expired(e: unknown) {
  return e instanceof RoomError && [401, 403, 404].includes(e.status);
}
function useReturnStatus(
  code: string,
  ticket: TicketData | null,
  reload: () => void,
  setStatus: (status: ReturnStatus) => void,
  setError: (error: string) => void,
) {
  useEffect(() => {
    if (!ticket) return;
    let active = true;
    let timer: number;
    const check = async () => {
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
        if (expired(e)) {
          clearReturn(code, ticket.id);
          reload();
          return;
        }
        setError(message(e));
      }
      timer = window.setTimeout(check, 3000);
    };
    void check();
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [ticket, code, reload, setStatus, setError]);
}
function restoreName(data: FormData, ticket: TicketData | null, retryName?: string) {
  return (
    retryName ?? String(data.get(ticket ? "newName" : "previous") ?? ticket?.name ?? "").trim()
  );
}
function isRejected(e: unknown): e is RoomError {
  return e instanceof RoomError && e.status < 500;
}
function markTaken(status?: ReturnStatus) {
  return status && { ...status, nameTaken: true };
}
function expireReturn(code: string, ticket: TicketData | null, reload: () => void) {
  if (!ticket) return;
  clearReturn(code, ticket.id);
  reload();
}
function useReturnRequest({ code, reload }: Props) {
  const [ticket, setTicket] = useState(() => savedReturn(code));
  const [status, setStatus] = useState<ReturnStatus>();
  const [error, setError] = useState("");
  const [pending, setPending] = useState(false);
  const [retryName, setRetryName] = useState(() =>
    ticket ? pendingRestoreName(code, ticket) : undefined,
  );

  useReturnStatus(code, retryName ? null : ticket, reload, setStatus, setError);
  function handleError(e: unknown) {
    setError(message(e));
    if (!isRejected(e)) return;
    setRetryName(undefined);
    if (e.reason === "NAME_TAKEN") setStatus(markTaken);
    if (e.reason === "RETURN_EXPIRED") expireReturn(code, ticket, reload);
  }
  return {
    ticket,
    status,
    retryName,
    error,
    pending,
    setPending,
    setError,
    setRetryName,
    setStatus,
    setTicket,
    handleError,
  };
}
function useRestore(props: Props) {
  const { code, onEnter } = props;
  const {
    ticket,
    status,
    retryName,
    error,
    pending,
    setPending,
    setError,
    setRetryName,
    setStatus,
    setTicket,
    handleError,
  } = useReturnRequest(props);
  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending) return;
    const data = new FormData(event.currentTarget);
    const name = restoreName(data, ticket, retryName);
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
      handleError(e);
    } finally {
      setPending(false);
    }
  }

  return { ticket, status, retryName, error, pending, submit };
}
export function RestorePlayer(props: Props) {
  const { code, closed, reload } = props;
  const { ticket, status, retryName, error, pending, submit } = useRestore(props);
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
      ) : (
        <ReturnDecision
          ticket={ticket}
          status={status}
          pending={pending}
          closed={closed}
          reload={reload}
        />
      )}
      {error && <p role="alert">{error}</p>}
    </form>
  );
}

function ReturnDecision({
  ticket,
  status,
  pending,
  closed,
  reload,
}: {
  ticket: TicketData;
  status?: ReturnStatus;
  pending: boolean;
  closed: boolean;
  reload: () => void;
}) {
  return !status ? (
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
  );
}
