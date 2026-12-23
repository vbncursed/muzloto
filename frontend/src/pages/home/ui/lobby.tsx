import { ReviewReturns } from "@/features/review-returns";
import { useEffect, useRef } from "react";
import { useRoom } from "./use-room";
import { Dialog } from "@/shared/ui/dialog";
import actions from "@/shared/ui/room-actions.module.css";
import { ManageRoom } from "@/features/manage-room";
import { LeaveRoom } from "@/features/leave-room";

import { Members } from "./members";
import { GameTable, GameMenu, LobbyCards, usePlay } from "@/features/play-game";
import type { Room, Session } from "@/entities/room";
import { InvitePlayer } from "@/features/invite-player";
import styles from "@/shared/ui/ticket.module.css";

interface Props {
  code: string;
  initial: Room | undefined;
  home: () => void;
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
      {room && session && <Content room={room} home={home} session={session} update={update} />}
      {!room && <button onClick={home}>На главную</button>}
    </div>
  );
}

interface ContentProps {
  room: Room;
  session: Session;
  update: (room: Room) => void;
  home: () => void;
}

function Content({ room, session, update, home }: ContentProps) {
  const table = usePlay(room, session, update);
  const code = room.code;
  const lobby = room.game.phase === "LOBBY";

  const { menu, dismiss } = useMenu();
  return (
    <>
      <div className={styles.invite}>
        {lobby && (
          <>
            Код комнаты
            <output>
              {[...code].map((digit, index) => (
                <span key={index} style={{ animationDelay: index * 65 + "ms" }}>
                  {digit}
                </span>
              ))}
            </output>
            {room.access === "CLOSED" && <strong className={actions.closed}>Вход закрыт</strong>}
          </>
        )}
        <div className={styles.tools + " " + actions.controls} data-playing={!lobby}>
          {!lobby && (
            <strong>
              Игра №{room.game.matchNumber} · {room.code}
            </strong>
          )}
          {lobby && <InvitePlayer code={code} />}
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
              <GameMenu key={room.game.phase} table={table} dismiss={dismiss} />
              <RoomActions
                room={room}
                session={session}
                update={update}
                home={home}
                host={table.host}
                dismiss={dismiss}
              />
            </div>
          </details>
        </div>
      </div>
      {table.host && !!room.pendingReturns?.length && (
        <ReviewReturns requests={room.pendingReturns} session={session} update={update} />
      )}

      {lobby ? (
        <>
          <LobbyCards table={table} />
          <Members room={room} update={update} />
        </>
      ) : (
        <GameTable table={table} />
      )}
    </>
  );
}

function useMenu() {
  const menu = useRef<HTMLDetailsElement>(null);
  useEffect(() => {
    function outside(e: Event) {
      if (menu.current && !menu.current.contains(e.target as Node)) menu.current.open = false;
    }
    function escape(e: KeyboardEvent) {
      if (e.key === "Escape") dismiss();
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
  return { menu, dismiss };
}

function RoomActions({
  room,
  session,
  update,
  home,
  host,
  dismiss,
}: ContentProps & { host: boolean; dismiss: () => void }) {
  if (!host)
    return (
      <>
        <button onClick={home}>На главную</button>
        <LeaveRoom session={session} home={home} dismiss={dismiss} />
      </>
    );
  if (room.game.phase !== "LOBBY" && room.game.phase !== "FINISHED") return null;
  return (
    <>
      <LeaveRoom host session={session} home={home} dismiss={dismiss} />
      <ManageRoom room={room} session={session} update={update} home={home} dismiss={dismiss} />
    </>
  );
}
