import { useState } from "react";
import type { Room } from "@/entities/room";
import { ModerationDialog } from "@/features/moderate-player";
import local from "./members.module.css";
import styles from "@/shared/ui/ticket.module.css";

export function Members({ room, update }: { room: Room; update: (room: Room) => void }) {
  const code = room.code;
  const [selected, select] = useState("");
  const player =
    room?.selfId === room?.hostId
      ? room?.members.find((member) => member.id === selected)
      : undefined;
  return (
    <>
      <div className={local.members} aria-live="polite">
        <strong>Игроки · {room.members.length}</strong>
        <ul>
          {room.members.map(({ id, name }) => {
            const seat = room.game.seats?.find((s) => s.playerId === id);
            return (
              <li className={styles.reveal} key={id}>
                <span>{name}</span>
                {seat && <small>{seat.ready ? "№" + seat.card : "Выбирает"}</small>}
                {id === room.hostId ? (
                  <small>Ведущий</small>
                ) : (
                  room.selfId === room.hostId && (
                    <button
                      className={local.manage}
                      aria-label={"Управление игроком " + name}
                      onClick={() => select(id)}
                    >
                      <svg
                        aria-hidden="true"
                        width="18"
                        height="4"
                        viewBox="0 0 18 4"
                        fill="currentColor"
                      >
                        <circle cx="2" cy="2" r="1.5" />
                        <circle cx="9" cy="2" r="1.5" />
                        <circle cx="16" cy="2" r="1.5" />
                      </svg>
                    </button>
                  )
                )}
              </li>
            );
          })}
        </ul>
      </div>
      {player && (
        <ModerationDialog
          player={player}
          code={code}
          onChange={update}
          onClose={() => select("")}
        />
      )}
    </>
  );
}
