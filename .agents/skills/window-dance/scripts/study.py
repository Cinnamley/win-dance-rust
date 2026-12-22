"""Inspect real map commands in playback order, including nested calls."""
from collections import defaultdict
from pathlib import Path
import argparse
import json

SAMPLE = Path(__file__).resolve().parents[1] / "assets/still-shining"


def timeline(chart):
    events = chart["events"]
    meter = chart["beatsPerBar"]
    def pos(e):
        return round((e.get("bar", 1)-1)*meter + e.get("beat", 1)-1, 7)
    tags = defaultdict(list)
    for i, event in enumerate(events):
        if event.get("tag"):
            tags[event["tag"]].append(i)
    origins = {name: min(pos(events[i]) for i in indices)
               for name, indices in tags.items() if name in chart.get("relativeTags", [])}
    stream, calls = [], []

    def visit(i, base=0, chain=()):
        if len(chain) > 12 or len(stream)+len(calls) >= 200000:
            raise ValueError("Tag expansion limit")
        e = events[i]
        b = round(base+pos(e), 7)
        if e["type"] != "TagAction":
            stream.append((b, i, chain))
        elif e.get("Action") == "Run":
            name = e["Tag"]
            if name not in tags:
                raise ValueError(f"Missing tag {name}")
            calls.append((b, i, name))
            for child in tags[name]:
                visit(child, b-origins.get(name, 0), chain+(i,))

    for i, e in enumerate(events):
        if not e.get("tag"):
            visit(i)
    return sorted(stream, key=lambda row: row[0]), calls


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--map", type=Path, default=SAMPLE)
    p.add_argument("--bars", type=int, nargs=2, default=[3, 3], metavar=("FIRST", "LAST"))
    p.add_argument("--art", action="store_true", help="List PNGs, colors and decoration events only")
    args = p.parse_args()
    chart = json.loads((args.map/"chart.json").read_text(encoding="utf-8-sig"))
    events = chart["events"]
    song = next(e for e in events if e["type"] == "PlaySong")
    meter, bpm = chart["beatsPerBar"], song["bpm"]
    print(chart["title"], song["song"]["filename"], bpm, "BPM", meter, "beats/bar")
    objects = {d["id"]: d for d in chart.get("decorations", [])}
    if args.art:
        for key, d in objects.items():
            kind = d.get("assetClass", "-")
            color = d.get("color", chart.get("decoColors", {}).get(kind, "original"))
            print(key, kind, d["rooms"], d.get("filename", d.get("character")), color)
    for b, i, chain in timeline(chart)[0]:
        bar, beat = divmod(b, meter)
        if not args.bars[0] <= bar+1 <= args.bars[1]:
            continue
        e = events[i]
        if args.art and e["type"] not in ("Move", "SetVisible"):
            continue
        t = chart.get("offsetMs", 0)/1000 + b*60/bpm
        data = {k:v for k,v in e.items() if k not in ("tag","bar","beat","type")}
        if "target" in e:
            data["asset"] = objects.get(e["target"], {}).get("assetClass", "unbound")
        print(f"{t:8.3f}s {int(bar)+1}/{beat+1:g}", "->".join(map(str, (*chain,i))),
              e["type"], json.dumps(data,ensure_ascii=False))
