import { useState, useCallback } from "react";
import { currentRoom, selectRoom, type Room } from "@/entities/room";
import { Lobby } from "./lobby";
import { JoinForm } from "@/features/join-room";

export function HomePage() {
  const [code, setCode] = useState(currentRoom);
  const [room, setRoom] = useState<Room>();
  function openRoom(code: string, result?: Room) {
    selectRoom(code);
    setRoom(result);
    setCode(code);
  }
  const home = useCallback(() => {
    selectRoom();
    setRoom(undefined);
    setCode(null);
  }, []);
  return code ? (
    <Lobby code={code} initial={room} home={home} />
  ) : (
    <JoinForm onEnter={(result) => openRoom(result.code, result)} resume={openRoom} />
  );
}
