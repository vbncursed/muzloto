import { winningCells, type GameView } from "@/entities/room";
import styles from "./card.module.css";

export function Card({ game }: { game: GameView }) {
  const numbers = game.numbers ?? [];
  const drawn = game.drawn ?? [];
  const completed = winningCells(numbers, drawn, game.round ?? 0);
  const marked = new Set(drawn);
  return (
    <div className={styles.grid} role="list" aria-label="Числа на карточке">
      {numbers.map((n) => (
        <div
          role="listitem"
          key={n}
          aria-label={marked.has(n) ? n + ", выпало" : String(n)}
          data-hit={marked.has(n)}
          data-line={completed.has(n)}
          data-fresh={n === drawn.at(-1)}
        >
          {n}
        </div>
      ))}
    </div>
  );
}
