import { useState } from "react";
import { canStart } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import ticket from "@/shared/ui/ticket.module.css";
import type { Table } from "../use-play";
import { Card } from "./card";
import styles from "./lobby-cards.module.css";

const cards = Array.from({ length: 40 }, (_, i) => i + 1);

function CardChoice({ table }: { table: Table }) {
  const { game, self, busy, send } = table;
  const [open, setOpen] = useState(false);
  const seat = game.seats?.find((player) => player.playerId === self);
  const occupied = new Set(game.seats?.filter((s) => s.playerId !== self).map((s) => s.card));
  async function choose(number: number) {
    if (await send("CARD", number)) setOpen(false);
  }
  return (
    <div className={styles.choice}>
      {seat?.card && !seat.ready && (
        <button className={ticket.action} disabled={busy} onClick={() => choose(seat.card!)}>
          Оставить карточку №{seat.card}
        </button>
      )}
      <div className={styles.buttons}>
        {seat?.ready && <strong>Карточка №{seat.card}</strong>}
        <button
          className={!seat?.card ? ticket.action : undefined}
          disabled={busy}
          onClick={() => setOpen(true)}
          aria-haspopup="dialog"
        >
          {seat?.card ? "Сменить" : "Выбрать карточку"}
        </button>
      </div>
      {seat?.ready && <Card game={game} />}
      {open && (
        <Dialog title="Номер карточки" busy={busy} onClose={() => setOpen(false)}>
          <div className={styles.hint}>
            Выберите номер с бумажной карточки. Занятые номера недоступны.
          </div>
          <div className={styles.picker}>
            {cards.map((number) => (
              <button
                key={number}
                aria-label={"Карточка №" + number}
                aria-pressed={number === seat?.card}
                disabled={busy || occupied.has(number)}
                onClick={() => choose(number)}
              >
                {number}
              </button>
            ))}
          </div>
          <button disabled={busy} onClick={() => setOpen(false)}>
            Отмена
          </button>
        </Dialog>
      )}
    </div>
  );
}

function Start({ table }: { table: Table }) {
  const { game, busy, send } = table;
  const seats = game.seats ?? [];
  const ready = seats.filter((s) => s.ready).length;
  const enough = seats.length >= 2;
  const hint = !game.musicReady
    ? "На сервере нужен полный набор из 90 треков."
    : !enough
      ? "Для старта нужны хотя бы два игрока."
      : "Готовы " + ready + " из " + seats.length;
  return (
    <div className={styles.choice}>
      <button
        className={ticket.action}
        disabled={busy || !canStart(seats, game.musicReady)}
        onClick={() => send("START")}
      >
        Начать игру
      </button>
      <div className={styles.hint} role="status">
        {hint}
      </div>
    </div>
  );
}
export function LobbyCards({ table }: { table: Table }) {
  return table.host ? <Start table={table} /> : <CardChoice table={table} />;
}
