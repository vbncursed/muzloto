import { useState, type SubmitEvent } from "react";
import { createRoom, joinRoom, lastRoom, RoomError, type Room } from "@/entities/room";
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
    if (!name) return setError("Введите имя.");
    setPending(true);
    setError("");
    const code = invite ?? String(data.get("code") ?? "");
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
  const { join, setJoin, pending, error, setError, submit } = useEntry(onEnter, invite);
  return (
    <form onSubmit={submit} className={styles.body}>
      {previous && resume && (
        <button type="button" disabled={pending} onClick={() => resume(previous)}>
          Вернуться в комнату {previous}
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
          Код комнаты
          <input
            name="code"
            inputMode="numeric"
            autoComplete="off"
            placeholder="6 цифр"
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
    </form>
  );
}
