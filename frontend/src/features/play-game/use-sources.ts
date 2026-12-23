import { useEffect, useRef, useState } from "react";
import { clipSource, type Session } from "@/entities/room";

export function useSources(session: Session, current?: number, next?: number) {
  const [sources, setSources] = useState<Map<number, string>>(() => new Map());
  const cache = useRef(new Map<number, string>());
  const [failure, setFailure] = useState("");
  const [attempt, setAttempt] = useState(0);
  const key = [current, next, attempt].join("/");
  useEffect(() => {
    let active = true;
    const tracks = [next, current].filter((n): n is number => !!n);
    const keep = new Map<number, string>();
    async function preload(number: number) {
      const url = cache.current.get(number) ?? (await clipSource(session, number));
      if (!active) return;
      keep.set(number, url);
      cache.current = keep;
      setSources(new Map(keep));
    }
    for (const n of tracks)
      void preload(n).catch(() => {
        if (active) setFailure(key);
      });
    return () => {
      active = false;
    };
  }, [session, current, next, key]);
  return {
    current: current && sources.get(current),
    next: next && sources.get(next),
    failed: failure === key,
    retry: () => setAttempt((n) => n + 1),
  };
}
