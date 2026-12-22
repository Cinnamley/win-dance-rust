"""Compile manually measured timestamps into a standalone Window Dance draft."""
import json
import math
import sys
from pathlib import Path


def compile_chart(c):
    bpm, meter, offset = c["bpm"], c["meter"], c["offsetMs"] / 1000
    if not (1 <= bpm <= 1000 and isinstance(meter, int) and 1 <= meter <= 64):
        raise ValueError("Invalid bpm or meter")
    events = []

    def emit(t, kind, **data):
        if not offset <= t < c["duration"]:
            raise ValueError(f"{kind} outside timeline at {t}")
        b = round((t - offset) * bpm / 60, 9)
        events.append(dict(bar=1 + math.floor(b / meter), beat=1 + b % meter,
                           type=kind, **data))

    def move(t, y, xy, beats=0):
        emit(t, "NewWindowDance", y=y, preset="Move", position=xy,
             easingDuration=beats, ease="InOutSine")

    emit(offset, "PlaySong", bpm=bpm, song=dict(filename=c["song"], volume=75))
    for y in range(8):
        room = 3 if y == 0 else 0 if y == 7 else 1
        emit(offset, "SetWindowContent", y=y, contentMode="Room", roomIndex=room)
        if y == 0:
            continue
        scale = [2.75, 2.75] if y == 7 else [0.55, 0.28]
        emit(offset, "WindowResize", y=y, scale=scale, duration=0, zoomMode="Fit")
        move(offset, y, [50, 50])
        emit(offset, "HideWindow", y=y, show=y in (1, 7), transparent=True,
             frameless=y == 7)
    emit(offset, "ReorderWindows", order=[7, 1, 2, 3, 4, 5, 6, 0])
    last = offset
    for index, phrase in enumerate(c["phrases"]):
        starts, end, d = phrase["split"], phrase["join"], phrase["travel"]
        seconds = d * 60 / bpm
        if not (len(starts) in (2, 4) and d > 0 and starts == sorted(starts)
                and last <= starts[0] and starts[-1] + 2 * seconds <= end + 1e-8):
            raise ValueError(f"Check split count, order or travel time in phrase {index+1}")
        targets = [[25, 50], [75, 50]] if len(starts) == 2 else [
            [20, 69], [40, 31], [60, 69], [80, 31]]
        if index % 2:
            targets.reverse()
        for y in range(2, len(starts) + 1):
            move(starts[0], y, [50, 50])
            emit(starts[0], "HideWindow", y=y, show=True, transparent=True, frameless=False)
        for y, (t, xy) in enumerate(zip(starts, targets), 1):
            move(t, y, xy, d)
            move(end - seconds, y, [50, 50], d)
            if y != 1:
                emit(end, "HideWindow", y=y, show=False)
        last = end

    last = offset
    for uid, line in enumerate(c.get("lines", []), 1):
        times, tokens = zip(*line["words"])
        if (times[0] < last or any(a >= b for a, b in zip(times, times[1:]))
                or times[-1] >= line["end"] or any(not s.strip() or
                any(k in s for k in ('/', '\n', '\r')) for s in tokens)):
            raise ValueError(f"Check timestamps or tokens in line {uid}")
        emit(times[0], "FloatingText", rooms=[0], id=uid, text="/".join(tokens),
             textPosition=[50, 16], anchor="MiddleCenter", size=22,
             color="FFFFFF", outlineColor="141426", mode="HideAbruptly")
        for t in (*times[1:], line["end"]):
            emit(t, "AdvanceText", id=uid)
        last = line["end"]
    events.sort(key=lambda e: (e["bar"], e["beat"]))
    return dict(title=c["title"], beatsPerBar=meter, offsetMs=c["offsetMs"],
                primaryBackdrop=True, smoothMoves=True, events=events)


if __name__ == "__main__":
    chart = compile_chart(json.loads(Path(sys.argv[1]).read_text(encoding="utf-8-sig")))
    data = json.dumps(chart, ensure_ascii=False, indent=2, allow_nan=False).encode("utf-8")
    if len(sys.argv) > 2:
        with open(sys.argv[2], "xb") as out:
            out.write(data)
    else:
        sys.stdout.buffer.write(data)
