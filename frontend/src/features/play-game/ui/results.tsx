import { useState } from "react";
import type { RoundResult } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import ticket from "@/shared/ui/ticket.module.css";
import type { Table } from "../use-play";
import styles from "./results.module.css";
import { clock } from "./time";

export function Winners({ results }: { results: RoundResult[] }) {
  return (
    <div className={styles.winners}>
      {results.map(({ round, winners }) => (
        <section key={round}>
          <strong>Тур {round}</strong>
          <div>
            {winners.map((w) => (
              <div key={w.playerId}>
                {w.name} <b>№{w.card}</b>
              </div>
            ))}
          </div>
        </section>
      ))}
    </div>
  );
}

function NextRound({ table }: { table: Table }) {
  const { game, host, busy, send } = table;
  const finished = game.phase === "FINISHED";
  if (!host) return null;
  return (
    <button
      className={ticket.action}
      disabled={busy}
      onClick={() => send(finished ? "RESET" : "ADVANCE")}
    >
      {finished ? "Новая игра" : "Начать тур " + ((game.round ?? 1) + 1)}
    </button>
  );
}
function Outcome({ table }: { table: Table }) {
  const { game } = table;
  const { results: winners = [], drawn = [], history = [] } = game;
  const finished = game.phase === "FINISHED";
  const record = history.at(-1);
  const aborted = finished && record?.aborted;
  return (
    <>
      {!aborted && (
        <div aria-hidden="true" className={styles.confetti}>
          {Array.from({ length: 16 }, (_, i) => (
            <i
              key={i}
              style={{ left: ((i * 37) % 100) + "%", animationDelay: ((i * 71) % 550) + "ms" }}
            />
          ))}
        </div>
      )}
      {finished && (
        <div className={styles.caption}>
          Треков · {drawn.length}　Время · {clock(record?.durationSeconds)}
        </div>
      )}
      <Winners results={finished ? winners : winners.slice(-1)} />
    </>
  );
}
export function Results({ table }: { table: Table }) {
  const { game, busy } = table;
  const [open, setOpen] = useState(true);
  const title =
    game.phase === "FINISHED"
      ? game.history?.at(-1)?.aborted
        ? "Игра остановлена"
        : "Итоги игры"
      : "Тур " + game.round + " завершён";
  return (
    <>
      <div className={styles.inline}>
        <button onClick={() => setOpen(true)}>{title}</button>
        {!open && <NextRound table={table} />}
      </div>
      {open && (
        <Dialog title={title} busy={busy} onClose={() => setOpen(false)}>
          <Outcome table={table} />
          <NextRound table={table} />
          <button disabled={busy} onClick={() => setOpen(false)}>
            К игре
          </button>
        </Dialog>
      )}
    </>
  );
}
