import { useState } from "react";
import { Dialog } from "@/shared/ui/dialog";
import actions from "@/shared/ui/room-actions.module.css";
import type { Table } from "../use-play";
import { History } from "./history";

type MenuProps = { table: Table; dismiss: () => void };

function HostMenu({ table, dismiss }: MenuProps) {
  const { game, busy, send } = table;
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  if (game.phase === "LOBBY")
    return (
      <a href="/cards.pdf" download="muzloto-cards.pdf" onClick={dismiss}>
        Карточки для печати
      </a>
    );
  if (game.phase === "FINISHED") return null;
  return (
    <>
      <button
        className={actions.secondary}
        onClick={() => {
          dismiss();
          setOpen(true);
        }}
      >
        Завершить игру
      </button>
      {open && (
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
export function GameMenu({ table, dismiss }: MenuProps) {
  const {
    game: { history = [] },
    host,
  } = table;
  const [open, setOpen] = useState(false);
  return (
    <>
      {history.length > 0 && (
        <button
          onClick={() => {
            dismiss();
            setOpen(true);
          }}
        >
          История игр
        </button>
      )}
      {host && <HostMenu table={table} dismiss={dismiss} />}
      {open && <History matches={history} onClose={() => setOpen(false)} />}
    </>
  );
}
