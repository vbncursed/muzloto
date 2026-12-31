import { useState } from "react";
import { canStart } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import ticket from "@/shared/ui/ticket.module.css";
import type { Table } from "../use-play";
import { Card } from "./card";
import styles from "./lobby-cards.module.css";

const cards = Array.from({ length: 40 }, (_, i) => i + 1);

interface PickerProps {
  table: Table;
  current?: number;
  choose: (number: number) => void;
  close: () => void;
}
function Picker({ table, current, choose, close }: PickerProps) {
  const { game, self, busy } = table;
  const occupied = new Set(game.seats?.filter((s) => s.playerId !== self).map((s) => s.card));
  return (
    <Dialog title="Номер карточки" busy={busy} onClose={() => close()}>
      <div className={styles.hint}>
        Выберите номер с бумажной карточки. Занятые номера недоступны.
      </div>
      <div className={styles.picker}>
        {cards.map((number) => (
          <button
            key={number}
            aria-label={"Карточка №" + number}
            aria-pressed={number === current}
            disabled={busy || occupied.has(number)}
            onClick={() => choose(number)}
          >
            {number}
          </button>
        ))}
      </div>
      <button disabled={busy} onClick={() => close()}>
        Отмена
      </button>
    </Dialog>
  );
}

function CardButtons({
  card,
  ready,
  busy,
  open,
}: {
  card?: number;
  ready?: boolean;
  busy: boolean;
  open: () => void;
}) {
  return (
    <div className={styles.buttons}>
      {ready && <strong>Карточка №{card}</strong>}
      <button
        className={!card ? ticket.action : undefined}
        disabled={busy}
        onClick={() => open()}
        aria-haspopup="dialog"
      >
        {card ? "Сменить" : "Выбрать карточку"}
      </button>
    </div>
  );
}

function CardChoice({ table }: { table: Table }) {
  const { game, self, busy, send } = table;
  const [open, setOpen] = useState(false);
  const { seats = [] } = game;
  const { card, ready } = seats.find((player) => player.playerId === self) ?? {};
  async function choose(number: number) {
    if (await send("CARD", number)) setOpen(false);
  }
  return (
    <div className={styles.choice}>
      {card && !ready && (
        <button className={ticket.action} disabled={busy} onClick={() => choose(card)}>
          Оставить карточку №{card}
        </button>
      )}
      <CardButtons card={card} ready={ready} busy={busy} open={() => setOpen(true)} />
      {ready && <Card game={game} />}
      {open && <Picker table={table} choose={choose} close={() => setOpen(false)} current={card} />}
    </div>
  );
}
function Start({ table }: { table: Table }) {
  const { game, busy, send } = table;
  const [manual, setManual] = useState(false);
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
      <div className={ticket.switch} role="group" aria-label="Режим розыгрыша">
        <button disabled={busy} aria-pressed={!manual} onClick={() => setManual(false)}>
          Случайно
        </button>
        <button disabled={busy} aria-pressed={manual} onClick={() => setManual(true)}>
          Бочонки
        </button>
      </div>
      <div className={styles.hint}>
        {manual
          ? "Тяните бочонки сами. Введите номер, включите трек и подтвердите его."
          : "Музлото выбирает номер и засчитывает его при запуске трека."}
      </div>
      <button
        className={ticket.action}
        disabled={busy || !canStart(seats, game.musicReady)}
        onClick={() => send({ action: "START", manual })}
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
