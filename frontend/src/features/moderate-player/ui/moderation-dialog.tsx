import { useState } from "react";
import { moderatePlayer, RoomError, type Room, type Player, type Action } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import styles from "./moderation-dialog.module.css";

interface Props {
  code: string;
  player: Player;
  onChange: (room: Room) => void;
  onClose: () => void;
}

function useModeration({ code, player, onChange, onClose }: Props) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  async function apply(action: Action) {
    if (busy) return;
    setBusy(true);
    try {
      onChange(await moderatePlayer(code, player.id, action));
      onClose();
    } catch (reason) {
      setError(
        reason instanceof RoomError
          ? reason.status === 404
            ? "Игрок уже вышел."
            : reason.message
          : "Не удалось связаться с сервером.",
      );
      setBusy(false);
    }
  }
  return { busy, error, apply };
}
export function ModerationDialog(props: Props) {
  const { player, onClose } = props;
  const [confirm, setConfirm] = useState(false);
  const { busy, error, apply } = useModeration(props);
  return (
    <Dialog
      title={confirm ? "Заблокировать игрока " + player.name + "?" : player.name}
      busy={busy}
      onClose={onClose}
    >
      {confirm ? (
        <div className={styles.description}>
          До закрытия комнаты игрок не сможет вернуться из этого браузера. Отменить блокировку
          нельзя.
        </div>
      ) : (
        <button className={styles.remove} disabled={busy} onClick={() => apply("REMOVE")}>
          Удалить
        </button>
      )}
      {error && <p role="alert">{error}</p>}
      <button
        key={String(confirm)}
        className={styles.block}
        disabled={busy}
        onClick={() => (confirm ? apply("BLOCK") : setConfirm(true))}
      >
        {confirm ? "Подтвердить блокировку" : "Заблокировать"}
      </button>
      <button disabled={busy} onClick={onClose}>
        Отмена
      </button>
    </Dialog>
  );
}
