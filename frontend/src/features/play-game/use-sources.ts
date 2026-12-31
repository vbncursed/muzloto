import { useEffect, useRef, useState } from "react";
import { clipSource, type Session } from "@/entities/room";

type Clip = Awaited<ReturnType<typeof clipSource>>;

export function useSources(session: Session, current?: number, next?: number) {
  const [sources, setSources] = useState<Map<number, Clip>>(() => new Map());
  const cache = useRef(new Map<number, Clip>());
  const [failure, setFailure] = useState("");
  const [attempt, setAttempt] = useState(0);
  const key = [current, next, attempt].join("/");
  useEffect(() => {
    let active = true;
    const tracks = [next, current].filter((n): n is number => !!n);
    const keep = new Map<number, Clip>();
    async function preload(number: number) {
      const clip = cache.current.get(number) ?? (await clipSource(session, number));
      if (!active) return;
      keep.set(number, clip);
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
  const clip = sources.get(current ?? 0);
  return {
    clip,
    current: clip?.src,
    next: sources.get(next ?? 0)?.src,
    failed: failure === key,
    retry: () => setAttempt((n) => n + 1),
  };
}
