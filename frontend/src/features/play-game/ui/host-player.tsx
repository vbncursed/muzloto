import ticket from "@/shared/ui/ticket.module.css";
import type { Table } from "../use-play";
import { useSources } from "../use-sources";
import { useClip } from "../use-clip";
import styles from "./table.module.css";
import { clock } from "./time";

export function HostPlayer({ table }: { table: Table }) {
  const { game, send, busy } = table;
  const { currentTrack: current, nextTrack: next, phase } = game;
  const audio = useClip(
    phase === "PAUSED" || (!!game.history?.at(-1)?.aborted && phase === "FINISHED"),
    current?.number,
  );
  const sources = useSources(table.session, current?.number, next?.number);
  const disabled = audio.loading || busy;
  const paused = phase === "PAUSED";

  async function draw() {
    if (next && sources.next && (await audio.listen(next, sources.next))) {
      if (!(await send("DRAW"))) audio.stop();
    }
  }
  async function toggle() {
    if (!paused) {
      if (await send("PAUSE")) audio.pause();
      return;
    }
    if (current && (!sources.current || !(await audio.listen(current, sources.current, true))))
      return;
    if (!(await send("RESUME"))) audio.pause();
  }

  if (phase !== "PLAYING" && !paused) return null;
  const waiting = paused ? current && !sources.current : !sources.next;
  return (
    <div className={styles.player}>
      {sources.failed && <button onClick={sources.retry}>Ошибка загрузки · Повторить</button>}
      {current && (
        <div className={styles.timeline}>
          <span>{clock(Math.floor(audio.elapsed))}</span>
          <progress
            aria-label="Воспроизведение"
            max={current.durationSeconds}
            value={audio.elapsed}
          />
          <span>{clock(current.durationSeconds)}</span>
        </div>
      )}
      <button
        className={ticket.action}
        disabled={disabled || waiting}
        onClick={paused ? toggle : draw}
      >
        {audio.loading || waiting
          ? "Загрузка…"
          : paused
            ? "Продолжить"
            : current
              ? "Следующий трек"
              : "Первый трек"}
      </button>
      {!paused && current && (
        <div className={styles.options}>
          <button disabled={disabled} onClick={toggle}>
            Пауза
          </button>
          <button
            disabled={disabled || !sources.current}
            onClick={() => sources.current && audio.listen(current, sources.current)}
          >
            {audio.playing ? "Сначала" : "Повторить трек"}
          </button>
        </div>
      )}
    </div>
  );
}
