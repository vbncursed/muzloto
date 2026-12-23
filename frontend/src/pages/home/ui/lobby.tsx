import { ReviewReturns } from "@/features/review-returns";
import { useEffect, useState, useRef } from "react";
import { loadSession, watchSession, getRoom, RoomError, type Room } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import actions from "@/shared/ui/room-actions.module.css";
import { ManageRoom } from "@/features/manage-room";
import { LeaveRoom } from "@/features/leave-room";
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
  const [session] = useState(() => loadSession(code));
  const [ended, setEnded] = useState(false);
  const revision = useRef(0);
  const previousHost = useRef(initial?.hostId);
  const refreshNow = useRef(() => {});
  const [room, setRoom] = useState(initial);
  const previousAccess = useRef(initial?.access);
  useEffect(() => {
    const access = room?.access;
    if (!access) return;
    if (previousAccess.current && previousAccess.current !== access) {
      notify("success", access === "CLOSED" ? "Вход закрыт" : "Вход открыт");
    }
    previousAccess.current = access;
  }, [room?.access]);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!session) {
      home();
      return;
    }
    let active = true;
    let timer: number;
    function stop(ended: boolean) {
      active = false;
      window.clearTimeout(timer);
      if (ended) setEnded(true);
      else home();
    }
    const unsubscribe = watchSession(code, session.token, stop);
    async function refresh() {
      if (!active) return;
      const version = ++revision.current;
      window.clearTimeout(timer);
      try {
        const result = await getRoom(code, session);
        if (active && version === revision.current) {
          if (
            previousHost.current &&
            previousHost.current !== result.hostId &&
            result.selfId === result.hostId
          ) {
            notify("success", "Теперь вы ведущий");
          }
          previousHost.current = result.hostId;
          setRoom(result);
          setError("");
        }
      } catch (reason) {
        if (!active || version !== revision.current) return;
        if (reason instanceof RoomError && [401, 403, 404].includes(reason.status)) {
          stop(reason.reason === "ROOM_ENDED");
          if (reason.reason !== "ROOM_ENDED" && reason.reason !== "LEFT")
            notify("error", reason.message);
          return;
        }
        setError("Связь потеряна. Переподключаемся…");
      } finally {
        if (active && version === revision.current) timer = window.setTimeout(refresh, 3000);
      }
    }
    const resume = () => {
      if (!document.hidden) void refresh();
    };
    refreshNow.current = resume;
    document.addEventListener("visibilitychange", resume);
    void refresh();
    return () => {
      active = false;
      unsubscribe();
      window.clearTimeout(timer);
      document.removeEventListener("visibilitychange", resume);
    };
  }, [code, home, session]);
  return {
    room,
    error,
    session,
    ended,
    update: (value: Room) => {
      revision.current++;
      refreshNow.current();
      setRoom(value);
      setError("");
    },
  };
}

export function Lobby({ code, initial, home: navigateHome }: Props) {
  const { room, error, update, session, ended } = useRoom(code, initial, navigateHome);
  const mounted = useRef(false);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);
  function home() {
    if (mounted.current) navigateHome();
  }
  const [selected, select] = useState("");
  const player =
    room?.selfId === room?.hostId
      ? room?.members.find((member) => member.id === selected)
      : undefined;
  const menu = useRef<HTMLDetailsElement>(null);
  useEffect(() => {
    function outside(e: Event) {
      if (menu.current && !menu.current.contains(e.target as Node)) menu.current.open = false;
    }
    function escape(e: KeyboardEvent) {
      if (e.key === "Escape" && menu.current?.open) {
        menu.current.open = false;
        menu.current.querySelector("summary")?.focus();
      }
    }
    document.addEventListener("pointerdown", outside);
    document.addEventListener("focusin", outside);
    document.addEventListener("keydown", escape);
    return () => {
      document.removeEventListener("pointerdown", outside);
      document.removeEventListener("focusin", outside);
      document.removeEventListener("keydown", escape);
    };
  }, []);
  function dismiss() {
    if (menu.current?.open) {
      menu.current.open = false;
      menu.current.querySelector("summary")?.focus();
    }
  }
  if (ended)
    return (
      <Dialog title="Ведущий завершил комнату" onClose={() => {}}>
        <div className={actions.hint}>Спасибо за игру!</div>
        <button onClick={home}>На главную</button>
      </Dialog>
    );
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
            {room.access === "CLOSED" && <strong className={actions.closed}>Вход закрыт</strong>}
            <div className={styles.tools}>
              <InvitePlayer code={code} />
              {session && (
                <details ref={menu} className={actions.menu}>
                  <summary aria-label="Меню комнаты">
                    <svg
                      width="20"
                      height="20"
                      aria-hidden="true"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="1.8"
                      strokeLinecap="round"
                    >
                      <path d="M2 5h16M2 10h16M2 15h16" />
                    </svg>
                  </summary>
                  <div className={actions.panel}>
                    {room.hostId === room.selfId ? (
                      <>
                        <LeaveRoom host session={session} home={home} dismiss={dismiss} />
                        <ManageRoom
                          room={room}
                          session={session}
                          update={update}
                          home={home}
                          dismiss={dismiss}
                        />
                      </>
                    ) : (
                      <>
                        <button onClick={home}>На главную</button>
                        <LeaveRoom session={session} home={home} dismiss={dismiss} />
                      </>
                    )}
                  </div>
                </details>
              )}
            </div>
          </div>
          {session && room.hostId === room.selfId && !!room.pendingReturns?.length && (
            <ReviewReturns requests={room.pendingReturns} session={session} update={update} />
          )}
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
      {!room && <button onClick={home}>На главную</button>}
    </div>
  );
}
