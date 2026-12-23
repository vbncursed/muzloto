import { parseInvite, loadSession } from "@/entities/room";
import { JoinForm } from "@/features/join-room";
import styles from "@/shared/ui/ticket.module.css";

function leaveInvite(code?: string) {
  if (code) sessionStorage.setItem("muzloto.room", code);
  else sessionStorage.removeItem("muzloto.room");
  location.replace("/");
}

export function InvitePage() {
  const code = parseInvite(location.pathname);
  return (
    <>
      {!code ? (
        <p className={styles.body} role="alert">
          Некорректная ссылка на комнату.
        </p>
      ) : loadSession(code) ? (
        <div className={styles.body}>
          <button className={styles.action} onClick={() => leaveInvite(code)}>
            Вернуться в комнату {code}
          </button>
        </div>
      ) : (
        <JoinForm invite={code} onEnter={(room) => leaveInvite(room.code)} />
      )}
      <button className={styles.back} onClick={() => leaveInvite()}>
        На главную
      </button>
    </>
  );
}
