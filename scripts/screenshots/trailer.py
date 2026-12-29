#!/usr/bin/env python3
"""Join the Microsoft Store trailer from its images (#1076). Needs ffmpeg.

    python3 scripts/screenshots/trailer.py FRAMES CAPTIONS OUT [lang ...]

FRAMES is out/trailer from shoot-windows.ps1, CAPTIONS the output of
trailer-captions.ps1. Writes OUT/<lang>.mp4: 1920x1080, 30 fps, 56 s,
H.264 with a silent AAC track. Every language uses the same images of the
app; only the caption band and the end card differ.
"""

import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# Caption line -> its length and the scenes under it with their lengths.
# "t2-carets" runs on under caption 4: its last image shows the marks.
BEATS = [
    (5, [("t1-goto", 5)]),
    (7, [("t1-goto", 7)]),
    (9, [("t2-carets", 9)]),
    (4, [("t2-carets", 4)]),
    (9, [("t3-markdown", 9)]),
    (6, [("t4-csv", 6)]),
    (6, [("t5-log", 6)]),
    (5, [("t6-light", 2.5), ("t7-contrast", 2.5)]),
]
CARD = 5


def frames(folder: Path, scene: str, length: float) -> list:
    """The scene's images with their times; the last one fills the rest."""
    lines = [x.split() for x in (folder / f"{scene}.txt").read_text(encoding="ascii").splitlines()]
    out = [[folder / name, float(sec)] for name, sec in lines]
    rest = length - sum(sec for _, sec in out[:-1])
    if rest < 1.5:
        raise SystemExit(f"{scene}: only {rest:.2f} s left for the last image, want 1.5 s")
    out[-1][1] = rest
    return out


def concat(items: list) -> str:
    text = "ffconcat version 1.0\n"
    for path, sec in items:
        text += f"file '{path.resolve()}'\nduration {sec:.3f}\n"
    return text + f"file '{items[-1][0].resolve()}'\n"  # the demuxer needs the last file again


def main() -> None:
    if len(sys.argv) < 4:
        raise SystemExit(__doc__)
    shots, captions, out = map(Path, sys.argv[1:4])
    langs = sys.argv[4:] or sorted(p.name for p in captions.iterdir() if p.is_dir())
    out.mkdir(parents=True, exist_ok=True)
    total: dict = {}
    for _, scenes in BEATS:
        for name, sec in scenes:
            total[name] = total.get(name, 0) + sec
    app = [item for name, sec in total.items() for item in frames(shots, name, sec)]
    length = sum(sec for sec, _ in BEATS)
    with tempfile.TemporaryDirectory(prefix="text3-trailer-") as tmp:
        (Path(tmp) / "app.txt").write_text(concat(app), encoding="utf-8")

        def one(lang: str) -> None:
            bands = [(captions / lang / f"{i}.png", sec) for i, (sec, _) in enumerate(BEATS, 1)]
            (Path(tmp) / f"{lang}.txt").write_text(concat(bands), encoding="utf-8")
            still = "fps=30,trim=duration={},setpts=PTS-STARTPTS,setsar=1,format=gbrp"
            graph = (f"[0:v]{still.format(length)}[a];[1:v]{still.format(length)}[b];"
                     f"[a][b]vstack[m];[2:v]{still.format(CARD)}[c];"
                     "[m][c]concat=n=2:v=1,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p[v]")
            subprocess.run(
                ["ffmpeg", "-v", "error", "-y",
                 "-f", "concat", "-safe", "0", "-i", f"{tmp}/app.txt",
                 "-f", "concat", "-safe", "0", "-i", f"{tmp}/{lang}.txt",
                 "-loop", "1", "-framerate", "30", "-t", str(CARD), "-i", str(captions / lang / "card.png"),
                 "-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo",
                 "-filter_complex", graph, "-map", "[v]", "-map", "3:a", "-t", str(length + CARD),
                 "-c:v", "libx264", "-preset", "medium", "-tune", "animation", "-crf", "16", "-g", "60",
                 "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
                 "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", str(out / f"{lang}.mp4")],
                check=True)
            print(f"{lang}: {out / lang}.mp4", flush=True)

        with ThreadPoolExecutor(2) as pool:
            list(pool.map(one, langs))


if __name__ == "__main__":
    main()
