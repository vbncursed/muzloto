"""Build a local, fixed 90-clip playlist without modifying the source library."""

import argparse
import array
import json
import math
from pathlib import Path
import random
import subprocess
import tempfile

RATE = 22050
SCALE = (0, 2, 4, 7, 9, 12, 14, 16, 19, 21)


def melody(number):
    """Render a short, deterministic bell melody with a bass accompaniment."""
    rng = random.Random(number)
    key = 48 + number % 12
    motif = [rng.randrange(2, 9) for _ in range(8)]
    sound = array.array("h")
    for beat in range(24):
        note = motif[beat % 8] if beat < 16 else rng.randrange(2, 9)
        pitch = 440 * 2 ** ((key + SCALE[note] - 69) / 12)
        bass = pitch / 4
        for i in range(RATE // 2):
            t = i / RATE
            wave = 2 * math.pi * pitch * t
            tone = math.sin(wave) + 0.25 * math.sin(2 * wave) + 0.35 * math.sin(2 * math.pi * bass * t)
            envelope = min(1, t * 80, (0.5 - t) * 50) * math.exp(-4 * t)
            sound.append(int(tone * envelope * 13000))
    return sound.tobytes()


def probe(path):
    raw = subprocess.check_output([
        "ffprobe", "-v", "error", "-show_entries", "format=duration:format_tags=artist,title",
        "-of", "json", path,
    ])
    return json.loads(raw)["format"]


def clip(number, source, folder):
    name = f"{number:02}.mp3"
    args = ["ffmpeg", "-v", "error", "-nostdin"]
    samples = None
    if source:
        metadata = probe(source)
        tags = {k.lower(): v for k, v in metadata.get("tags", {}).items()}
        artist, _, title = source.stem.partition(" - ")
        artist = tags.get("artist") or (artist if title else "Локальная коллекция")
        title = tags.get("title") or title or source.stem
        length = float(metadata["duration"])
        seconds = min(30, int(length))
        offset = min(45, max(0, int((length - seconds) / 2)))
        args += ["-ss", str(offset), "-i", source]
    else:
        artist, title, seconds = "Музлото", f"Демо-мелодия №{number}", 12
        args += ["-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "pipe:0"]
        samples = melody(number)
    args += ["-map", "0:a:0", "-map_metadata", "-1", "-t", str(seconds),
             "-af", f"afade=t=out:st={seconds - 1}:d=1", "-c:a", "libmp3lame",
             "-b:a", "128k", folder / name]
    subprocess.run(args, input=samples, check=True)
    if seconds < 1 or float(probe(folder / name)["duration"]) < seconds:
        raise ValueError(f"Short clip: {name}")
    return dict(number=number, artist=artist, title=title, file=name,
                startSeconds=0, durationSeconds=seconds)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, nargs="?")
    parser.add_argument("--demo-fill", action="store_true", help="fill empty slots with demo tunes")
    parser.add_argument("--out", type=Path, default=Path("media"))
    args = parser.parse_args()
    files = []
    if args.source:
        if not args.source.is_dir():
            parser.error("Choose an existing folder")
        files = sorted(f for f in args.source.rglob("*") if f.suffix.lower() == ".mp3" and f.is_file())
    if len(files) < 90 and not args.demo_fill:
        parser.error("Need 90 MP3s or --demo-fill")
    args.out.mkdir(exist_ok=True, parents=True)
    tracks = args.out / "tracks"
    if (args.out / "playlist.json").exists() or (tracks.exists() and any(tracks.iterdir())):
        parser.error("Choose an empty output folder to protect the existing playlist")
    with tempfile.TemporaryDirectory(dir=args.out) as temp:
        staging = Path(temp)
        songs = [clip(i + 1, files[i] if i < len(files) else None, staging) for i in range(90)]
        tracks.mkdir(exist_ok=True)
        for song in songs:
            (staging / song["file"]).rename(tracks / song["file"])
        (args.out / "playlist.json").write_text(json.dumps(songs, ensure_ascii=False, indent=2) + "\n")
    print(f"90 clips ready, including {max(90-len(files), 0)} demos")


if __name__ == "__main__":
    main()
