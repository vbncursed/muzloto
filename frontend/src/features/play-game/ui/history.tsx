import { standings, type MatchRecord } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import { Winners } from "./results";
import { clock } from "./time";
import styles from "./history.module.css";

function RecordDetails({ record }: { record: MatchRecord }) {
  return (
    <details>
      <summary>
        Игра №{record.matchNumber} · {clock(record.durationSeconds)}
        {record.aborted ? " · Остановлена" : ""}
      </summary>
      <Winners results={record.results ?? []} />
      <details>
        <summary>Игроки · {record.players.length}</summary>
        {record.players.map((s) => (
          <div key={s.playerId}>
            {s.name} · №{s.card}
          </div>
        ))}
      </details>
      {!!record.drawn?.length && (
        <details>
          <summary>Треки · {record.drawn.length}</summary>
          {record.drawn.map((n) => {
            const track = record.tracks?.find((t) => t.number === n);
            return (
              <div key={n}>
                {n} · {track?.artist} — {track?.title}
              </div>
            );
          })}
        </details>
      )}
    </details>
  );
}

export function History({ matches, onClose }: { matches: MatchRecord[]; onClose: () => void }) {
  return (
    <Dialog title="История игр" onClose={onClose}>
      <div className={styles.history}>
        <table>
          <thead>
            <tr>
              <th>Игрок</th>
              <th>Игр</th>
              <th>Побед</th>
            </tr>
          </thead>
          <tbody>
            {standings(matches).map(({ playerId, name, games, wins }) => (
              <tr key={playerId}>
                <td>{name}</td>
                <td>{games}</td>
                <td>{wins}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {[...matches].reverse().map((record) => (
          <RecordDetails key={record.matchNumber} record={record} />
        ))}
      </div>
      <button onClick={onClose}>Закрыть</button>
    </Dialog>
  );
}
