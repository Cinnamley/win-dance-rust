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

    def move(t, y, xy, beats=0, preset="Move", ease="InOutSine"):
        emit(t, "NewWindowDance", y=y, preset=preset, position=xy,
             easingDuration=beats, ease=ease)

    emit(offset, "PlaySong", bpm=bpm, song=dict(filename=c["song"], volume=75))
    tracks = c.get("tracks")
    if tracks is not None and (not tracks or c.get("phrases")):
        raise ValueError("Choose nonempty tracks or legacy phrases")
    for y in range(8):
        room = 3 if y == 0 else 0 if y == 7 else 1
        emit(offset, "SetWindowContent", y=y, contentMode="Room", roomIndex=room)
        if y == 0:
            continue
        if tracks and y != 7:
            emit(offset, "HideWindow", y=y, show=False)
            continue
        scale = [2.75, 2.75] if y == 7 else [0.55, 0.28]
        emit(offset, "WindowResize", y=y, scale=scale, duration=0, zoomMode="Fit")
        move(offset, y, [50, 50])
        emit(offset, "HideWindow", y=y, show=y in (1, 7), transparent=True,
             frameless=y == 7)
    emit(offset, "ReorderWindows", order=[7, 1, 2, 3, 4, 5, 6, 0])
    last = offset
    # Each window has its own clock. Position and scale may overlap.
    for key, rows in (tracks or {}).items():
        if key not in "1 2 3 4 5 6".split() or not rows:
            raise ValueError(f"Invalid or empty track {key}")
        y = int(key)
        prev = offset
        positioned = sized = False
        for row in rows:
            t = row["t"]
            if t < prev or row.keys() - {"t","xy","move","preset","ease","size","resize","show","front"}:
                raise ValueError(f"Check track {key} at {t}")
            prev = t
            for field, duration in (("xy","move"), ("size","resize")):
                if field not in row and duration not in row:
                    continue
                pair, d = row.get(field), row.get(duration, 0)
                if (not isinstance(pair, list) or len(pair) != 2 or
                        not any(v is not None for v in pair) or
                        not 0 <= d <= (c["duration"] - t) * bpm / 60):
                    raise ValueError(f"Invalid {field} on {key} at {t}")
                if field == "xy":
                    preset = row.get("preset", "Move")
                    if preset not in ("Move", "Wrap"):
                        raise ValueError(f"Expected Move or Wrap at {t}")
                    move(t, y, pair, d, preset, row.get("ease", "InOutSine"))
                    positioned |= None not in pair
                else:
                    if any(v is not None and not .01 <= v <= 2 for v in pair):
                        raise ValueError(f"Scale outside .01..2 at {t}")
                    emit(t, "WindowResize", y=y, scale=pair, duration=d,
                         zoomMode="Fit", ease="InOutSine")
                    sized |= None not in pair
            if "show" in row:
                if row["show"] and not (positioned and sized):
                    raise ValueError(f"Set xy and size before showing {key}")
                emit(t, "HideWindow", y=y, show=row["show"], transparent=True, frameless=False)
            if row.get("front"):
                emit(t, "ReorderWindows", order=[7,y]+[i for i in range(1,7) if i != y]+[0])
    # Compatibility for old cues.json files only.
    for index, phrase in enumerate(c.get("phrases", [])):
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
                primaryBackdrop=True, smoothMoves=c.get("smoothMoves", True), events=events)


if __name__ == "__main__":
    chart = compile_chart(json.loads(Path(sys.argv[1]).read_text(encoding="utf-8-sig")))
    data = json.dumps(chart, ensure_ascii=False, indent=2, allow_nan=False).encode("utf-8")
    if len(sys.argv) > 2:
        with open(sys.argv[2], "xb") as out:
            out.write(data)
    else:
        sys.stdout.buffer.write(data)
