import { copyText } from "@/shared/ui/copy-text";
import { useEffect, useState, useRef } from "react";
import { getRoom, RoomError, type Room } from "@/entities/room";
import { notify } from "@/shared/ui/notifications";
import { ModerationDialog } from "@/features/moderate-player";
import { InvitePlayer } from "@/features/invite-player";
import styles from "@/shared/ui/ticket.module.css";

interface Props {
  code: string;
  initial: Room | undefined;
  home: () => void;
}

function useRoom(code: string, initial: Room | undefined, home: () => void) {
  const revision = useRef(0);
  const [room, setRoom] = useState(initial);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    let timer: number;
    async function refresh() {
      const version = revision.current;
      try {
        const result = await getRoom(code);
        if (!active) return;
        if (version === revision.current) setRoom(result);
        setError("");
      } catch (reason) {
        if (!active) return;
        if (reason instanceof RoomError && [401, 403, 404].includes(reason.status)) {
          home();
          notify("error", reason.message);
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
  }, [code, home]);
  return {
    room,
    error,
    update: (value: Room) => {
      revision.current++;
      setRoom(value);
      setError("");
    },
  };
}

export function Lobby({ code, initial, home }: Props) {
  const { room, error, update } = useRoom(code, initial, home);
  const [selected, select] = useState("");
  const player = room?.members.find((member) => member.id === selected);
  async function copyCode() {
    try {
      await copyText(code);
      notify("success", "Код скопирован");
    } catch {
      notify("error", "Не удалось скопировать код. Попробуйте ещё раз.");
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
            <div className={styles.tools}>
              <button onClick={copyCode}>Скопировать код</button>
              <InvitePlayer code={code} />
            </div>
          </div>
          <div aria-live="polite">
            <strong>Игроки · {room.members.length}</strong>
            <ul>
              {room.members.map(({ id, name }) => (
                <li className={styles.reveal} key={id}>
                  <span>{name}</span>
                  {id === room.hostId ? (
                    <small>Ведущий</small>
                  ) : (
                    room.selfId === room.hostId && (
                      <button
                        className={styles.manage}
                        aria-label={"Управление игроком " + name}
                        onClick={() => select(id)}
                      >
                        <svg
                          aria-hidden="true"
                          width="18"
                          height="4"
                          viewBox="0 0 18 4"
                          fill="currentColor"
                        >
                          <circle cx="2" cy="2" r="1.5" />
                          <circle cx="9" cy="2" r="1.5" />
                          <circle cx="16" cy="2" r="1.5" />
                        </svg>
                      </button>
                    )
                  )}
                </li>
              ))}
            </ul>
          </div>
        </>
      )}
      {player && (
        <ModerationDialog
          player={player}
          code={code}
          onChange={update}
          onClose={() => select("")}
        />
      )}
      <button onClick={home}>На главную</button>
    </div>
  );
}
