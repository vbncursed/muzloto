import { useEffect, useState } from "react";
import { toast } from "sonner";
import { getRoom, RoomError, type Room } from "@/entities/room";
import styles from "./home-page.module.css";

interface Props {
  code: string;
  initial: Room | undefined;
  home: () => void;
}

function useRoom(code: string, initial: Room | undefined) {
  const [room, setRoom] = useState(initial);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    let timer: number;
    async function refresh() {
      try {
        const result = await getRoom(code);
        if (!active) return;
        setRoom(result);
        setError("");
      } catch (reason) {
        if (!active) return;
        if (reason instanceof RoomError && reason.status === 404) {
          setRoom(undefined);
          setError("Комната больше не существует.");
          return;
        }
        setError("Связь потеряна. Переподключаемся…");
      }
      timer = window.setTimeout(refresh, 3000);
    }
    void refresh();
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [code]);
  return { room, error };
}

export function Lobby({ code, initial, home }: Props) {
  const { room, error } = useRoom(code, initial);
  async function copyCode() {
    try {
      await navigator.clipboard.writeText(code);
      toast.success("Код скопирован", { id: "room-code" });
    } catch {
      toast.error("Выделите код и скопируйте вручную", { id: "room-code", duration: 4500 });
    }
  }
  return (
    <div className={styles.body}>
      {error && <p role="alert">{error}</p>}
      {!room && !error && <p>Открываем комнату…</p>}
      {room && (
        <>
          <div className={styles.invite}>
            Код комнаты
            <output>
              {[...code].map((digit, index) => (
                <span key={index} style={{ animationDelay: index * 65 + "ms" }}>
                  {digit}
                </span>
              ))}
            </output>
            <button onClick={copyCode}>Скопировать код</button>
          </div>
          <div aria-live="polite">
            <strong>Игроки · {room.players.length}</strong>
            <ul>
              {room.players.map((name, index) => (
                <li className={styles.reveal} key={name}>
                  <span>{name}</span>
                  {index === 0 && <small>Ведущий</small>}
                </li>
              ))}
            </ul>
          </div>
        </>
      )}
      <button onClick={home}>На главную</button>
    </div>
  );
}
