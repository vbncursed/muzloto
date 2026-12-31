import { useEffect, useRef, useState } from "react";
import ticket from "@/shared/ui/ticket.module.css";
import { barrelNumber, canConfirm } from "../playback";
import { useClip } from "../use-clip";
import type { Table } from "../use-play";
import { useSources } from "../use-sources";
import { Timeline } from "./host-player";
import styles from "./table.module.css";

// Wait briefly for a second digit before requesting a full MP3 on mobile.
function useBarrelSource(table: Table, number?: number) {
  const [pending, setPending] = useState<number>();
  useEffect(() => {
    if (!number || number >= 10) return;
    const timer = setTimeout(() => setPending(number), 250);
    return () => clearTimeout(timer);
  }, [number]);
  const wait = number && number < 10 && pending !== number;
  return useSources(table.session, wait ? undefined : number);
}

function useBarrel(table: Table) {
  const [input, setInput] = useState("");
  const number = barrelNumber(input);
  const drawn = table.game.drawn ?? [];
  const sources = useBarrelSource(table, number);
  const aborted = table.game.phase === "FINISHED" && !!table.game.history?.at(-1)?.aborted;
  const audio = useClip(aborted, number);
  function change(value: string) {
    audio.stop();
    setInput(value);
  }
  return {
    input,
    change,
    number,
    audio,
    sources,
    count: drawn.length,
    counted: number !== undefined && drawn.includes(number),
    ready: canConfirm(number, audio.started, drawn),
    busy: table.busy || audio.loading,
  };
}

type Barrel = ReturnType<typeof useBarrel>;

function TrackInfo({ barrel }: { barrel: Barrel }) {
  const { number, input, sources, counted } = barrel;
  if (!input) return <>Введите номер от 1 до 90</>;
  if (!number) return <>Нужен номер от 1 до 90</>;
  if (sources.failed) return <button onClick={sources.retry}>Ошибка загрузки · Повторить</button>;
  if (!sources.clip) return <>Загружаем трек…</>;
  const { track } = sources.clip;
  return (
    <div>
      <strong>{track.title}</strong>
      <div className={styles.artist}>{track.artist}</div>
      <div className={styles.count}>{counted ? "Уже засчитан" : "Ещё не засчитан"}</div>
    </div>
  );
}

function Listen({ barrel }: { barrel: Barrel }) {
  const {
    audio,
    busy,
    sources: { clip },
  } = barrel;
  if (!clip || audio.started === undefined) {
    return (
      <button
        className={ticket.action}
        disabled={!clip || busy}
        onClick={() => clip && audio.listen(clip.track, clip.src)}
      >
        Включить трек
      </button>
    );
  }
  return (
    <>
      <Timeline track={clip.track} elapsed={audio.elapsed} />
      <div className={styles.options}>
        <button
          disabled={busy}
          onClick={() => (audio.playing ? audio.pause() : audio.listen(clip.track, clip.src, true))}
        >
          {audio.playing ? "Пауза" : "Продолжить"}
        </button>
        <button disabled={busy} onClick={() => audio.listen(clip.track, clip.src)}>
          Сначала
        </button>
      </div>
    </>
  );
}

export function BarrelPlayer({ table }: { table: Table }) {
  const barrel = useBarrel(table);
  const field = useRef<HTMLInputElement>(null);
  const { number, counted, busy, ready } = barrel;
  if (table.game.phase !== "PLAYING") return null;
  function confirm() {
    if (number && ready) void table.send({ action: "DRAW", trackNumber: number });
  }
  function next() {
    barrel.change("");
    field.current?.focus();
  }
  return (
    <div className={styles.player}>
      <label className={styles.caption} htmlFor="barrel">
        Номер бочонка
        <span>Засчитано {barrel.count} из 90</span>
      </label>
      <div className={styles.barrel}>
        <input
          id="barrel"
          inputMode="numeric"
          autoComplete="off"
          placeholder="№"
          value={barrel.input}
          disabled={busy}
          onFocus={(e) => e.target.select()}
          onChange={(e) => barrel.change(e.target.value)}
        />
        <div aria-live="polite">
          <TrackInfo barrel={barrel} />
        </div>
      </div>
      <Listen barrel={barrel} />
      {counted ? (
        <button className={ticket.action} disabled={busy} onClick={next}>
          Следующий бочонок
        </button>
      ) : (
        <button
          className={ready ? ticket.action : undefined}
          disabled={!ready || busy}
          onClick={confirm}
        >
          {number ? "Засчитать №" + number : "Засчитать номер"}
        </button>
      )}
    </div>
  );
}
