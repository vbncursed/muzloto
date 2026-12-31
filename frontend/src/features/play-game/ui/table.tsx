import type { Table } from "../use-play";
import { BarrelPlayer } from "./barrel-player";
import { Card } from "./card";
import { HostPlayer } from "./host-player";
import { Results } from "./results";
import styles from "./table.module.css";

const targets = ["Строка", "Строка и столбец", "Строка, столбец и диагональ"];

function CurrentTrack({ table }: { table: Table }) {
  const {
    host,
    game: { phase, currentTrack: track, drawn = [] },
  } = table;
  return (
    <div className={styles.track} aria-live="polite" aria-atomic="true">
      {track ? (
        <>
          <strong key={track.number} className={styles.number}>
            {track.number}
          </strong>
          <div>
            <strong>{track.title}</strong>
            <div className={styles.artist}>{track.artist}</div>
            <div className={styles.count}>
              {phase === "PAUSED" ? "Пауза · " : ""}
              {drawn.length} / 90
            </div>
          </div>
        </>
      ) : (
        <strong>{host ? "Включите звук на устройстве" : "Ждём первый трек"}</strong>
      )}
    </div>
  );
}
function PlayerCard({ table }: { table: Table }) {
  const { game, self } = table;
  const card = game.seats?.find((s) => s.playerId === self)?.card;
  const drawn = game.drawn ?? [];
  if (!card) return null;
  return (
    <div>
      <div className={styles.caption}>
        <strong>Карточка №{card}</strong>
        <span>{game.numbers?.filter((n) => drawn.includes(n)).length ?? 0} из 36</span>
      </div>
      <Card game={game} />
    </div>
  );
}
export function GameTable({ table }: { table: Table }) {
  const { game, host } = table;
  const { round = 1, phase, drawn = [] } = game;

  const manual = host && game.manual && phase !== "PAUSED";
  const result = phase === "ROUND_OVER" || phase === "FINISHED";
  return (
    <section className={styles.table}>
      <div className={styles.target}>
        Тур {round} · {targets[round - 1]}
      </div>
      {(!manual || result) && <CurrentTrack table={table} />}
      {manual ? (
        <BarrelPlayer key={round} table={table} />
      ) : host ? (
        <HostPlayer table={table} />
      ) : (
        <PlayerCard table={table} />
      )}
      {result && <Results key={phase + round} table={table} />}
      <DrawHistory drawn={drawn} />
    </section>
  );
}

function DrawHistory({ drawn }: { drawn: number[] }) {
  if (!drawn.length) return null;
  return (
    <details className={styles.draws}>
      <summary>Выпавшие числа · {drawn.length}</summary>
      <div>
        {[...drawn].reverse().map((n) => (
          <b key={n}>{n}</b>
        ))}
      </div>
    </details>
  );
}
