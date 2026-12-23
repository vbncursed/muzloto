import { useState, type SubmitEvent } from "react";
import {
  departedRoom,
  createRoom,
  joinRoom,
  lastRoom,
  RoomError,
  message,
  type Room,
} from "@/entities/room";
import styles from "@/shared/ui/ticket.module.css";

function readEntry(
  event: SubmitEvent<HTMLFormElement>,
  join: boolean,
  invite?: string,
): { error: string } | { code: string; name: string } | null {
  const data = new FormData(event.currentTarget);
  const name = String(data.get("name")).trim();
  const code = invite ?? String(data.get("code") ?? "").trim();
  if (join && !/^\d{6}$/.test(code)) {
    return { error: invalidCode(code) };
  }
  if (isRestore(event)) {
    location.assign("/join/" + code + "#restore");
    return null;
  }
  if (!name) return { error: "Введите имя." };

  return { code, name };
}
function invalidCode(code: string) {
  return /^[a-z0-9]{4}-?[a-z0-9]{4}$/i.test(code)
    ? "Это персональный код. Введите 6 цифр из лобби и выберите «Восстановить участие»."
    : "Введите 6 цифр из лобби.";
}
function isRestore(event: SubmitEvent<HTMLFormElement>) {
  return (
    (event.nativeEvent as globalThis.SubmitEvent).submitter?.getAttribute("value") === "restore"
  );
}
function isClosed(reason: unknown) {
  return reason instanceof RoomError && reason.reason === "JOIN_CLOSED";
}
function useEntry(onEnter: (room: Room) => void, invite?: string) {
  const [join, setJoin] = useState(!!invite);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState("");
  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending) return;
    const entry = readEntry(event, join, invite);
    if (!entry) return;
    if ("error" in entry) return setError(entry.error);
    const { code, name } = entry;
    setPending(true);
    setError("");
    try {
      const result = await (join ? joinRoom(code, name) : createRoom(name));
      onEnter(result);
    } catch (reason) {
      if (isClosed(reason)) {
        location.replace("/join/" + code);
        return;
      }
      setError(message(reason));
    } finally {
      setPending(false);
    }
  }
  return { join, setJoin, pending, error, setError, submit };
}

function PreviousRooms({ resume, pending }: { resume: (code: string) => void; pending: boolean }) {
  const previous = lastRoom();
  const departed = departedRoom();
  return (
    <>
      {" "}
      {previous && (
        <button type="button" disabled={pending} onClick={() => resume(previous)}>
          Вернуться в комнату {previous}
        </button>
      )}
      {departed && (
        <button
          type="button"
          disabled={pending}
          onClick={() => location.assign("/join/" + departed + "#restore")}
        >
          Восстановить участие · {departed}
        </button>
      )}
    </>
  );
}
function submitLabel(pending: boolean, join: boolean, invite?: string) {
  return pending
    ? "Подключаемся…"
    : invite
      ? "Присоединиться"
      : join
        ? "Войти в комнату"
        : "Создать комнату";
}
export function JoinForm({
  invite,
  onEnter,
  resume,
}: {
  invite?: string;
  resume?: (code: string) => void;
  onEnter: (room: Room) => void;
}) {
  const { join, setJoin, pending, error, setError, submit } = useEntry(onEnter, invite);
  const showCode = join && !invite;
  return (
    <form noValidate onSubmit={submit} className={styles.body}>
      {resume && <PreviousRooms resume={resume} pending={pending} />}
      {invite ? (
        <div className={styles.invite}>
          Вас пригласили в комнату<output>{invite}</output>
        </div>
      ) : (
        <div className={styles.switch}>
          {["Новая комната", "Войти по коду"].map((label, index) => (
            <button
              type="button"
              key={label}
              disabled={pending}
              aria-pressed={join === (index === 1)}
              onClick={() => {
                setJoin(index === 1);
                setError("");
              }}
            >
              {label}
            </button>
          ))}
        </div>
      )}
      <label>
        Ваше имя
        <input
          name="name"
          autoComplete="nickname"
          placeholder="Например, Саша"
          required
          maxLength={24}
        />
      </label>
      {showCode && (
        <label className={styles.reveal}>
          Номер комнаты
          <input
            name="code"
            inputMode="numeric"
            autoComplete="off"
            placeholder="6 цифр из лобби"
            onChange={() => setError("")}
            pattern="[0-9]{6}"
            required
          />
        </label>
      )}
      {error && <p role="alert">{error}</p>}
      <button className={styles.action} disabled={pending}>
        {submitLabel(pending, join, invite)}
      </button>
      {showCode && (
        <button type="submit" disabled={pending} value="restore">
          Восстановить участие
        </button>
      )}
    </form>
  );
}
