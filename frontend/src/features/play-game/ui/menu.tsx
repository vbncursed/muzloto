import { useState } from "react";
import { Dialog } from "@/shared/ui/dialog";
import actions from "@/shared/ui/room-actions.module.css";
import type { Table } from "../use-play";
import { History } from "./history";

export function GameMenu({ table, dismiss }: { table: Table; dismiss: () => void }) {
  const { game, host, busy, send } = table;
  const [dialog, setDialog] = useState<"history" | "finish">();
  const close = () => setDialog(undefined);
  const active = game.phase !== "LOBBY" && game.phase !== "FINISHED";
  return (
    <>
      {!!game.history?.length && (
        <button
          onClick={() => {
            dismiss();
            setDialog("history");
          }}
        >
          История игр
        </button>
      )}
      {host && game.phase === "LOBBY" && (
        <a href="/cards.pdf" download="muzloto-cards.pdf" onClick={dismiss}>
          Карточки для печати
        </a>
      )}
      {host && active && (
        <button
          className={actions.secondary}
          onClick={() => {
            dismiss();
            setDialog("finish");
          }}
        >
          Завершить игру
        </button>
      )}
      {dialog === "history" && <History matches={game.history ?? []} onClose={close} />}
      {dialog === "finish" && active && (
        <Dialog title="Завершить игру?" busy={busy} onClose={close}>
          <div className={actions.hint}>
            Розыгрыш остановится. Результаты прошедших туров останутся в истории комнаты.
          </div>
          <button disabled={busy} onClick={close}>
            Отмена
          </button>
          <button className={actions.danger} disabled={busy} onClick={() => send("FINISH")}>
            Завершить игру
          </button>
        </Dialog>
      )}
    </>
  );
}
