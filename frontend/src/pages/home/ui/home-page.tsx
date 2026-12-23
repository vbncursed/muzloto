import { useState, type SubmitEvent } from "react";
import { createRoom, joinRoom, RoomError, type Room } from "@/entities/room";
import { Lobby } from "./lobby";
import styles from "./home-page.module.css";

const sessionKey = "muzloto.room";

function savedCode() {
  const code = sessionStorage.getItem(sessionKey);
  return code && /^\d{6}$/.test(code) ? code : null;
}

export function HomePage() {
  const [code, setCode] = useState(savedCode);
  const [room, setRoom] = useState<Room>();
  function openRoom(result: Room) {
    sessionStorage.setItem(sessionKey, result.code);
    setRoom(result);
    setCode(result.code);
  }
  function home() {
    sessionStorage.removeItem(sessionKey);
    setRoom(undefined);
    setCode(null);
  }
  return (
    <main className={styles.desktop}>
      <div className={styles.snow} aria-hidden="true" />
      <section className={styles.ticket}>
        <header>
          <div className={styles.edition}>Новогодний выпуск</div>
          <h1>Музлото</h1>
        </header>
        {code ? <Lobby code={code} initial={room} home={home} /> : <Entry onEnter={openRoom} />}
      </section>
    </main>
  );
}

function attemptId(code: string, name: string) {
  const key = "muzloto.attempt";
  const signature = JSON.stringify([code, name]);
  const saved = sessionStorage.getItem(key);
  if (saved?.startsWith(signature + ":")) return saved.slice(signature.length + 1);
  const id = crypto.getRandomValues(new Uint32Array(4)).join("-");
  sessionStorage.setItem(key, signature + ":" + id);
  return id;
}

function useEntry(onEnter: (room: Room) => void) {
  const [join, setJoin] = useState(false);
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
    try {
      const code = String(data.get("code") ?? "");
      const id = attemptId(code, name);
      const result = await (join ? joinRoom(code, name, id) : createRoom(name, id));
      sessionStorage.removeItem("muzloto.attempt");
      onEnter(result);
    } catch (reason) {
      setError(
        reason instanceof RoomError ? reason.message : "Нет связи с сервером. Попробуйте ещё раз.",
      );
    } finally {
      setPending(false);
    }
  }
  return { join, setJoin, pending, error, setError, submit };
}

function Entry({ onEnter }: { onEnter: (room: Room) => void }) {
  const { join, setJoin, pending, error, setError, submit } = useEntry(onEnter);
  return (
    <form onSubmit={submit} className={styles.body}>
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
      {join && (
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
        {pending ? "Подключаемся…" : join ? "Войти в комнату" : "Создать комнату"}
      </button>
    </form>
  );
}
