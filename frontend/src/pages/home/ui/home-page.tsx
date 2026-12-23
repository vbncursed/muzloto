import { useState, useCallback } from "react";
import { type Room } from "@/entities/room";
import { Lobby } from "./lobby";
import { JoinForm } from "@/features/join-room";

const sessionKey = "muzloto.room";

function savedCode() {
  const code = sessionStorage.getItem(sessionKey);
  return code && /^\d{6}$/.test(code) ? code : null;
}

export function HomePage() {
  const [code, setCode] = useState(savedCode);
  const [room, setRoom] = useState<Room>();
  function openRoom(result: Room) {
    sessionStorage.setItem(sessionKey, result.code);
    setRoom(result);
    setCode(result.code);
  }
  const home = useCallback(() => {
    sessionStorage.removeItem(sessionKey);
    setRoom(undefined);
    setCode(null);
  }, []);
  return code ? (
    <Lobby code={code} initial={room} home={home} />
  ) : (
    <JoinForm onEnter={openRoom} resume={setCode} />
  );
}
