"""Create a non-destructive, editable Window Dance map from one Ogg Vorbis song."""
from pathlib import Path
import argparse
import json
import math
import re
import shutil
import struct


def duration(path):
    with path.open("rb") as file:
        header = file.read(4096)
        start = header.find(b"\x01vorbis")
        if not header.startswith(b"OggS") or start < 0:
            raise ValueError("Expected a single Ogg Vorbis stream")
        rate = struct.unpack_from("<I", header, start + 12)[0]
        file.seek(max(0, path.stat().st_size - 131072))
        tail = file.read()
        page = tail.rfind(b"OggS\x00")
        if page < 0 or not rate or tail[page+5] & 4 == 0:
            raise ValueError("Cannot read the final Ogg page")
        return struct.unpack_from("<q", tail, page + 6)[0] / rate


def create(args):
    if not re.fullmatch("[a-z0-9]+(?:-[a-z0-9]+)*", args.name):
        raise ValueError("Use a lowercase slug such as night-drive")
    if not 1 <= args.bpm <= 1000 or not 1 <= args.meter <= 64:
        raise ValueError("Expected BPM 1..1000 and meter 1..64")
    seconds = duration(args.audio)
    beats = math.floor((seconds - args.offset_ms / 1000) * args.bpm / 60)
    if beats < 4 or beats > 40000 or args.offset_ms < 0:
        raise ValueError("Expected 4..40000 usable beats after a nonnegative offset")
    title = args.title or args.audio.stem
    events = []

    def add(t, kind, **fields):
        bar, beat = divmod(t, args.meter)
        events.append(dict(bar=bar+1, beat=beat+1, type=kind, **fields))

    add(0, "PlaySong", song=dict(filename="song.ogg", volume=65), bpm=args.bpm)
    # Keep room 3 exclusive to the transparent fullscreen window.
    add(0, "SetWindowContent", y=0, contentMode="Room", roomIndex=3)
    landing = min(2, beats / 4)
    add(0, "CustomFlash", rooms=[3], background=True, endColor="0E2134",
        endOpacity=52, duration=landing, ease="InOutSine")
    add(0, "FloatingText", rooms=[3], id=1, text=title.replace("/", "∕"),
        textPosition=[50, 50], size=max(9, min(54, 850 // max(1, len(title)))),
        color="FFF3D6", anchor="MiddleCenter", mode="FadeOut")
    # Transparent clients keep the native captions visible above and below the title.
    for i, sign in [(1, -1), (2, 1)]:
        delay = (i-1) * landing / 2
        add(delay, "SetWindowContent", y=i, contentMode="Room", roomIndex=i)
        add(delay, "WindowResize", y=i, scale=[0.4, 0.21] if i == 1 else [0.32, 0.42], zoomMode="Fit", duration=0)
        add(delay + landing * .15, "WindowResize", y=i, zoomMode="Fit",
            scale=[.72, .28] if i == 1 else [.45, .57],
            duration=landing * (.8 if i == 1 else .55), ease="InOutSine")
        add(beats * (.53 if i == 1 else .64), "WindowResize", y=i, zoomMode="Fit",
            scale=[.48, .44] if i == 1 else [.56, .19],
            duration=landing * .4, ease="InOutSine")
        add(delay, "RenameWindow", y=i, action="Set", text=title)
        add(delay, "NewWindowDance", y=i, preset="Move",
            position=[50 + 100*sign, 50 + 21*sign], easingDuration=0)
        add(delay, "HideWindow", y=i, show=True, transparent=True, frameless=False)
        add(delay, "NewWindowDance", y=i, preset="Move",
            position=[50 + 30*sign, 50 + 21*sign], easingDuration=landing*.7, ease="OutCubic")
        add(delay+landing*.7, "NewWindowDance", y=i, preset="Sway",
            position=[50 + 30*sign, 50 + 21*sign], angle=180 if sign > 0 else 0,
            amplitude=38 if i == 1 else 26, frequency=1 / (i * args.meter), subEase="InOutSine",
            easingDuration=landing, ease="InOutSine")
        add(0, "NewWindowDance", tag="win", y=i, preset="Move", position=[50, 50] if i == 1 else [142, 112],
            easingDuration=landing * (.85 if i == 1 else .55), ease="InOutCubic")
        add(landing * (.9 if i == 1 else .6), "HideWindow", tag="win", y=i, show=False)
    add(beats-landing, "TagAction", Action="Run", Tag="win")
    add(beats-landing, "AdvanceText", id=1, fadeOutDuration=landing * 0.8)
    add(beats-landing, "CustomFlash", rooms=[3], background=True, endColor="0E2134",
        endOpacity=0, duration=landing * 0.9, ease="InOutSine")
    chart = dict(title=title, beatsPerBar=args.meter, offsetMs=args.offset_ms,
                 primaryBackdrop=True, smoothMoves=True, events=events)
    out = args.maps / args.name
    out.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(args.audio, out / "song.ogg")
    if args.art != "none":
        from deco import attach
        attach(chart, out/"deco", "Grid", "intro-grid", args.art, 0,
               min(args.meter*2, beats-1), 3, "87D8CE")
    (out / "chart.json").write_text(json.dumps(chart, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
    print(f"{out} | {seconds:.2f}s | {beats} beats | {len(events)} source events")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name")
    parser.add_argument("audio", type=Path)
    parser.add_argument("--bpm", type=float, required=True)
    parser.add_argument("--meter", type=int, default=4)
    parser.add_argument("--offset-ms", type=int, default=0)
    parser.add_argument("--title")
    parser.add_argument("--art", choices=["generate","reference","none"], default="generate",
                        help="Create a dot grid, reuse the sample grid, or skip decoration")
    parser.add_argument("--maps", type=Path, default=Path("maps"))
    try:
        create(parser.parse_args())
    except (ValueError, OSError, struct.error) as exc:
        parser.error(str(exc))

