import { useEffect, useRef, useState, type RefObject } from "react";
import type { Track } from "@/entities/room";
import { notify } from "@/shared/ui/notifications";
import { clipProgress, positionClip } from "./playback";

type AudioRef = RefObject<HTMLAudioElement | null>;

function createClip(
  track: Track,
  src: string,
  audio: AudioRef,
  update: (value: number) => void,
  onPause: () => void,
  onError: () => void,
) {
  const clip = new Audio();
  clip.src = src;
  clip.dataset.track = String(track.number);
  if (track.startSeconds) clip.currentTime = track.startSeconds;
  clip.ontimeupdate = () => {
    if (audio.current !== clip) return;
    const seconds = clipProgress(track, clip.currentTime);
    if (seconds >= track.durationSeconds) clip.pause();
    update(seconds);
  };
  clip.onpause = () => {
    if (audio.current === clip) onPause();
  };
  clip.onerror = () => {
    if (audio.current === clip) onError();
  };
  return clip;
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

function useAudio(paused: boolean, current?: number) {
  const audio = useRef<HTMLAudioElement | null>(null);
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
  return audio;
}

export function useClip(paused: boolean, current?: number) {
  const audioRef = useAudio(paused, current);
  const [started, setStarted] = useState<number>();
  const [elapsed, setElapsed] = useState(0);
  const [loading, setLoading] = useState(false);
  const [playing, setPlaying] = useState(false);
  function pause() {
    audioRef.current?.pause();
  }
  function stop() {
    pause();
    audioRef.current = null;
    setPlaying(false);
    setStarted(undefined);
    setElapsed(0);
  }
  function interrupted() {
    stop();
    notify("error", "Звук прервался. Включите трек ещё раз.");
  }
  async function listen(track: Track, src: string, resume = false) {
    if (audioRef.current && audioRef.current.src !== src) stop();
    const clip =
      audioRef.current ??
      createClip(track, src, audioRef, setElapsed, () => setPlaying(false), interrupted);
    if (audioRef.current) positionClip(clip, track, resume);
    audioRef.current = clip;
    setLoading(true);
    try {
      await startPlaying(clip);
      if (audioRef.current !== clip) return false;
      setStarted(track.number);
      setPlaying(true);
      return true;
    } catch {
      if (audioRef.current === clip) {
        stop();
        notify("error", "Трек не запустился. Проверьте соединение и повторите.");
      }
      return false;
    } finally {
      setLoading(false);
    }
  }
  return { started, elapsed, loading, playing, listen, stop, pause };
}
