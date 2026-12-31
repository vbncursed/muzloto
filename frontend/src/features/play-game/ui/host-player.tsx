import type { GameView, Track } from "@/entities/room";
import ticket from "@/shared/ui/ticket.module.css";
import type { Table } from "../use-play";
import { useSources } from "../use-sources";
import { useClip } from "../use-clip";
import { startTrack } from "../playback";
import styles from "./table.module.css";
import { clock } from "./time";

function shouldPause(game: GameView) {
  return game.phase === "PAUSED" || (game.phase === "FINISHED" && !!game.history?.at(-1)?.aborted);
}
function usePlayer(table: Table) {
  const { currentTrack: current, nextTrack: next, phase } = table.game;
  const audio = useClip(shouldPause(table.game), current?.number);
  const sources = useSources(table.session, current?.number, next?.number);
  const disabled = audio.loading || table.busy;
  const resume = phase === "PAUSED";
  const track = resume ? current : next;
  const source = resume ? sources.current : sources.next;
  return { table, audio, sources, disabled, resume, track, source };
}
type Player = ReturnType<typeof usePlayer>;

export function Timeline({ track, elapsed }: { track: Track; elapsed: number }) {
  return (
    <div className={styles.timeline}>
      <span>{clock(Math.floor(elapsed))}</span>
      <progress aria-label="Воспроизведение" max={track.durationSeconds} value={elapsed} />
      <span>{clock(track.durationSeconds)}</span>
    </div>
  );
}
function PlayButton({ player }: { player: Player }) {
  const { table, track, source, audio, resume, disabled } = player;
  const waiting = audio.loading || !source;
  const label = resume ? "Продолжить" : table.game.currentTrack ? "Следующий трек" : "Первый трек";
  return (
    <button
      className={ticket.action}
      disabled={disabled || waiting}
      onClick={() => track && startTrack(audio, track, source, table.send, resume)}
    >
      {waiting ? "Загрузка…" : label}
    </button>
  );
}
function PlaybackOptions({ player, current }: { player: Player; current: Track }) {
  const { table, audio, sources, disabled } = player;
  async function pause() {
    if (await table.send("PAUSE")) audio.pause();
  }
  const source = sources.current;
  return (
    <div className={styles.options}>
      <button disabled={disabled} onClick={pause}>
        Пауза
      </button>
      <button
        disabled={disabled || !source}
        onClick={() => source && audio.listen(current, source)}
      >
        {audio.playing ? "Сначала" : "Повторить трек"}
      </button>
    </div>
  );
}
export function HostPlayer({ table }: { table: Table }) {
  const player = usePlayer(table);
  const { audio, sources, resume } = player;
  const { currentTrack: current, phase } = table.game;
  if (phase !== "PLAYING" && !resume) return null;
  return (
    <div className={styles.player}>
      {sources.failed && <button onClick={sources.retry}>Ошибка загрузки · Повторить</button>}
      {current && <Timeline track={current} elapsed={audio.elapsed} />}
      <PlayButton player={player} />
      {!resume && current && <PlaybackOptions player={player} current={current} />}
    </div>
  );
}
