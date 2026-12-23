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

export function Results({ table }: { table: Table }) {
  const { game, host, busy, send } = table;
  const [open, setOpen] = useState(true);
  const finished = game.phase === "FINISHED";
  const record = game.history?.at(-1);
  const aborted = finished && record?.aborted;
  const title = finished
    ? aborted
      ? "Игра остановлена"
      : "Итоги игры"
    : "Тур " + game.round + " завершён";
  const winners = game.results ?? [];
  const moveOn = host && (
    <button
      className={ticket.action}
      disabled={busy}
      onClick={() => send(finished ? "RESET" : "ADVANCE")}
    >
      {finished ? "Новая игра" : "Начать тур " + ((game.round ?? 1) + 1)}
    </button>
  );
  return (
    <>
      <div className={styles.inline}>
        <button onClick={() => setOpen(true)}>{title}</button>
        {moveOn}
      </div>
      {open && (
        <Dialog title={title} busy={busy} onClose={() => setOpen(false)}>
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
              Треков · {game.drawn?.length ?? 0}　Время · {clock(record?.durationSeconds)}
            </div>
          )}
          <Winners results={finished ? winners : winners.slice(-1)} />
          {moveOn}
          <button disabled={busy} onClick={() => setOpen(false)}>
            К игре
          </button>
        </Dialog>
      )}
    </>
  );
}
