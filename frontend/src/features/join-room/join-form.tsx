import { useState, type SubmitEvent } from "react";
import {
  departedRoom,
  createRoom,
  joinRoom,
  lastRoom,
  RoomError,
  type Room,
} from "@/entities/room";
import styles from "@/shared/ui/ticket.module.css";

function useEntry(onEnter: (room: Room) => void, invite?: string) {
  const [join, setJoin] = useState(!!invite);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState("");
  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending) return;
    const data = new FormData(event.currentTarget);
    const name = String(data.get("name")).trim();
    const code = invite ?? String(data.get("code") ?? "").trim();
    if (join && !/^\d{6}$/.test(code)) {
      return setError(
        /^[a-z0-9]{4}-?[a-z0-9]{4}$/i.test(code)
          ? "Это персональный код. Введите 6 цифр из лобби и выберите «Восстановить участие»."
          : "Введите 6 цифр из лобби.",
      );
    }
    if (
      (event.nativeEvent as globalThis.SubmitEvent).submitter?.getAttribute("value") === "restore"
    ) {
      location.assign("/join/" + code + "#restore");
      return;
    }
    if (!name) return setError("Введите имя.");
    setPending(true);
    setError("");
    try {
      const result = await (join ? joinRoom(code, name) : createRoom(name));
      onEnter(result);
    } catch (reason) {
      if (reason instanceof RoomError && reason.reason === "JOIN_CLOSED") {
        location.replace("/join/" + code);
        return;
      }
      setError(
        reason instanceof RoomError ? reason.message : "Нет связи с сервером. Попробуйте ещё раз.",
      );
    } finally {
      setPending(false);
    }
  }
  return { join, setJoin, pending, error, setError, submit };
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
  const previous = lastRoom();
  const departed = departedRoom();
  const { join, setJoin, pending, error, setError, submit } = useEntry(onEnter, invite);
  return (
    <form noValidate onSubmit={submit} className={styles.body}>
      {previous && resume && (
        <button type="button" disabled={pending} onClick={() => resume(previous)}>
          Вернуться в комнату {previous}
        </button>
      )}
      {departed && resume && (
        <button
          type="button"
          disabled={pending}
          onClick={() => location.assign("/join/" + departed + "#restore")}
        >
          Восстановить участие · {departed}
        </button>
      )}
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
      {join && !invite && (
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
        {pending
          ? "Подключаемся…"
          : invite
            ? "Присоединиться"
            : join
              ? "Войти в комнату"
              : "Создать комнату"}
      </button>
      {join && !invite && (
        <button type="submit" disabled={pending} value="restore">
          Восстановить участие
        </button>
      )}
    </form>
  );
}
