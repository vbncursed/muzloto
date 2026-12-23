import { useEffect, useRef, useState } from "react";
import type { Track } from "@/entities/room";
import { notify } from "@/shared/ui/notifications";

function load(audio: HTMLAudioElement, track: Track, src: string) {
  audio.src = src;
  const start = track.startSeconds ?? 0;
  if (start > 0) audio.currentTime = start;
}

async function startPlaying(audio: HTMLAudioElement) {
  let timer: number | undefined;
  try {
    await Promise.race([
      audio.play(),
      new Promise<never>((_, reject) => {
        timer = window.setTimeout(() => reject(new Error("Audio timeout")), 7000);
      }),
    ]);
  } finally {
    window.clearTimeout(timer);
  }
}

export function useClip(paused: boolean, current?: number) {
  const audio = useRef<HTMLAudioElement | null>(null);
  const [elapsed, setElapsed] = useState(0);
  const [loading, setLoading] = useState(false);
  const [playing, setPlaying] = useState(false);

  useEffect(
    () => () => {
      audio.current?.pause();
      audio.current = null;
    },
    [],
  );

  useEffect(() => {
    if (paused || audio.current?.dataset.track !== String(current)) audio.current?.pause();
  }, [paused, current]);

  function stop() {
    audio.current?.pause();
    audio.current = null;
    setPlaying(false);
    setElapsed(0);
  }

  function create(track: Track, src: string) {
    const clip = new Audio();
    clip.dataset.track = String(track.number);
    load(clip, track, src);
    const start = track.startSeconds ?? 0;
    clip.ontimeupdate = () => {
      if (audio.current !== clip) return;
      const seconds = clip.currentTime - start;
      if (seconds >= track.durationSeconds) clip.pause();
      setElapsed(Math.max(0, Math.min(seconds, track.durationSeconds)));
    };
    clip.onpause = () => {
      if (audio.current === clip) setPlaying(false);
    };
    clip.onerror = () => {
      if (audio.current === clip) {
        stop();
        notify("error", "Звук прервался. Включите трек ещё раз.");
      }
    };
    return clip;
  }
  async function listen(track: Track, src: string, resume = false) {
    if (!resume || audio.current?.ended || audio.current?.src !== src) stop();
    const clip = audio.current ?? create(track, src);
    audio.current = clip;
    setLoading(true);
    try {
      await startPlaying(clip);
      if (audio.current !== clip) return false;
      setPlaying(true);
      return true;
    } catch {
      if (audio.current === clip) {
        stop();
        notify("error", "Трек не запустился. Проверьте соединение и повторите.");
      }
      return false;
    } finally {
      setLoading(false);
    }
  }
  return { elapsed, loading, playing, listen, stop, pause: () => audio.current?.pause() };
}
