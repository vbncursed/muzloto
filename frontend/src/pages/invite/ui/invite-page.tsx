import { useCallback, useEffect, useState } from "react";
import {
  getRoom,
  loadSession,
  parseInvite,
  roomAccess,
  RoomError,
  savedReturn,
  selectRoom,
  clearReturn,
  clearDeparture,
  type Access,
} from "@/entities/room";
import { JoinForm } from "@/features/join-room";
import { RestorePlayer } from "@/features/restore-player";
import styles from "@/shared/ui/ticket.module.css";

function leaveInvite(code?: string) {
  selectRoom(code);
  location.replace("/");
}

type Screen = Access | "RESUME" | "MISSING" | "OFFLINE" | "BLOCKED" | "CHECKING";
async function check(code: string): Promise<Screen> {
  const session = loadSession(code);
  if (session) {
    try {
      await getRoom(code, session);
      return "RESUME";
    } catch (e) {
      if (!(e instanceof RoomError && e.status === 401)) throw e;
    }
  }
  return (await roomAccess(code)).access;
}

function failedCheck(code: string, e: unknown): Screen {
  if (!(e instanceof RoomError)) return "OFFLINE";
  if (e.status !== 404) return e.reason === "BLOCKED" ? "BLOCKED" : "OFFLINE";
  const ticket = savedReturn(code);
  if (ticket) clearReturn(code, ticket.id);
  clearDeparture(code);
  return "MISSING";
}
function useInvitation(code: string) {
  const [screen, setScreen] = useState<Screen>("CHECKING");
  const [restore, setRestore] = useState(false);
  const [revision, setRevision] = useState(0);
  const reload = useCallback(() => {
    setScreen("CHECKING");
    setRevision((v) => v + 1);
  }, []);
  useEffect(() => {
    let active = true;
    check(code)
      .then((result) => {
        if (!active) return;
        setScreen(result);
        setRestore(!!savedReturn(code) || (revision === 0 && location.hash === "#restore"));
      })
      .catch((e) => {
        if (!active) return;
        setScreen(failedCheck(code, e));
      });
    window.addEventListener("storage", reload);
    return () => {
      active = false;
      window.removeEventListener("storage", reload);
    };
  }, [code, revision, reload]);
  return { screen, restore, setRestore, reload };
}
function Invitation({ code }: { code: string }) {
  const { screen, restore, setRestore, reload } = useInvitation(code);
  if (["OPEN", "CLOSED"].includes(screen))
    return (
      <InviteEntry
        code={code}
        closed={screen === "CLOSED"}
        restore={restore}
        reload={reload}
        onRestore={() => setRestore(true)}
      />
    );
  if (screen === "CHECKING") return <div className={styles.body}>Проверяем приглашение…</div>;
  if (screen === "RESUME")
    return (
      <div className={styles.body}>
        <button className={styles.action} onClick={() => leaveInvite(code)}>
          Вернуться в комнату {code}
        </button>
      </div>
    );
  if (screen === "MISSING" || screen === "BLOCKED")
    return (
      <p role="alert" className={styles.body}>
        {screen === "MISSING" ? "Комната больше не существует." : "Вход в эту комнату заблокирован"}
      </p>
    );

  return (
    <div className={styles.body}>
      Нет связи с сервером.<button onClick={reload}>Повторить</button>
    </div>
  );
}
function InviteEntry({
  code,
  closed,
  restore,
  reload,
  onRestore,
}: {
  code: string;
  closed: boolean;
  restore: boolean;
  reload: () => void;
  onRestore: () => void;
}) {
  if (restore)
    return (
      <RestorePlayer
        code={code}
        closed={closed}
        onEnter={() => leaveInvite(code)}
        reload={reload}
      />
    );
  return (
    <>
      {closed ? (
        <div className={styles.body}>
          <strong>Вход закрыт</strong>
          <div>Ведущий временно ограничил вход в комнату {code}.</div>
          <button onClick={reload}>Проверить ещё раз</button>
        </div>
      ) : (
        <JoinForm invite={code} onEnter={() => leaveInvite(code)} />
      )}
      <button className={styles.back} onClick={onRestore}>
        Восстановить участие
      </button>
    </>
  );
}

export function InvitePage() {
  const code = parseInvite(location.pathname);
  return (
    <>
      {code ? (
        <Invitation code={code} />
      ) : (
        <p className={styles.body} role="alert">
          Некорректная ссылка на комнату.
        </p>
      )}
      <button className={styles.back} onClick={() => leaveInvite()}>
        На главную
      </button>
    </>
  );
}
