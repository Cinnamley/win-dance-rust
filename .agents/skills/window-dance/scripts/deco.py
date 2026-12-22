"""Attach a generated, reference or user PNG to a new chart. Python 3.9+."""
import argparse
import json
import math
from pathlib import Path
import re
import struct
import zlib
from study import SAMPLE

# Reference basename, initial coverage in units of source pixels.
CLASSES = {
    "Grid": ("squaretile", [22, 22]), "Ribbon": ("spiralthing", [1, 20]),
    "Spark": ("fireworkpre-explosion", [1, 1]), "Ball": ("baseball", [3, 3]),
    "CloudNear": ("clouds1", [1, 1]), "CloudFar": ("clouds2", [1, 1]),
    "Wipe": ("transition1", [2, 2]), "Border": ("whatarethesecalled", [2, 2]),
    "Halo": ("brokenglow", [5.5, 5.5]), "Grain": ("granularcircl1", [2, 2]),
    "Haze": ("granularcirclblur2", [2, 2]),
}
PNG = b"\x89PNG\r\n\x1a\n"


def generate(kind):
    """Procedural white alpha masks, without external dependencies."""
    dims = {"Grid": (16,16), "Ribbon": (64,16), "Spark": (17,17)}
    if kind not in dims:
        raise ValueError("Use Grid, Ribbon or Spark for generated masks")
    w,h = dims[kind]

    def alpha(x,y):
        if kind == "Grid":
            return 255 if abs(x-8) + abs(y-8) <= 1 else 0
        if kind == "Spark":
            return 255 if (abs(x-8)+1)*(abs(y-8)+1) <= 9 else 0
        distance = abs(y-7.5-5.5*math.sin(2*math.pi*x/w))
        return round(255*max(0, 1-distance/1.25))

    def chunk(name, data):
        return (struct.pack(">I",len(data)) + name + data
                + struct.pack(">I",zlib.crc32(name+data)))

    rows = b"".join(b"\0"+b"".join(bytes((255,255,255,alpha(x,y))) for x in range(w))
                    for y in range(h))
    return PNG + chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,6,0,0,0)) + chunk(b"IDAT",zlib.compress(rows)) + chunk(b"IEND",b"")


def attach(chart, folder, kind, key, source, start, length, room, color):
    if not re.fullmatch(r"[A-Za-z0-9_-]+",key):
        raise ValueError("Use a simple unique ID")
    if any(d["id"] == key for d in chart.get("decorations", [])):
        raise ValueError(f"Duplicate ID {key}")
    if not math.isfinite(start+length) or start < 0 or length <= 0:
        raise ValueError("Use a nonnegative start and a positive length in beats")
    if color.startswith("pal"):
        if not color[3:].isdigit() or int(color[3:]) >= len(chart.get("colorPalette", [])):
            raise ValueError("Palette entry missing")
    elif color != "original" and not re.fullmatch("#?[0-9a-fA-F]{6}(?:[0-9a-fA-F]{2})?",color):
        raise ValueError("Expected original, palN, RRGGBB or RRGGBBAA")
    name, scale = CLASSES[kind]
    if source == "generate":
        data = generate(kind)
    else:
        path = SAMPLE/(name+".png") if source == "reference" else Path(source)
        data = path.read_bytes()
    if not data.startswith(PNG) or len(data)<33 or data[12:16]!=b"IHDR":
        raise ValueError("Expected a PNG image")
    w,h = struct.unpack(">II",data[16:24])
    if not (0 < w <= 2048 and 0 < h <= 2048):
        raise ValueError("Expected PNG dimensions 1..2048")
    if kind == "Grid":
        scale = [352/w,198/h]
    elif kind == "Ribbon":
        scale = [1,352/h]
    elif kind in ("CloudNear", "CloudFar"):
        scale = [352/w,198/h]
    meter = chart["beatsPerBar"]
    def cue(b, event, **kw):
        bar, beat = divmod(b, meter)
        return dict(bar=int(bar)+1,beat=beat+1,type=event,target=key,**kw)
    pos = [-75,50] if kind == "Wipe" else [50,50]
    events = [cue(start,"Move",position=pos,scale=scale,duration=0,ease="Linear"),
              cue(start,"SetVisible",visible=True)]
    if kind in ("Spark","Ball","Wipe"):
        end = {"Spark":dict(scale=[0,0],angle=270), "Ball":dict(position=[90,65],angle=720),
               "Wipe":dict(position=[175,50])}[kind]
        events.append(cue(start,"Move",duration=length,ease="Linear",**end))
    events.append(cue(start+length,"SetVisible",visible=False))
    filename = key+".png"
    chart.setdefault("decorations",[]).append(dict(type="Sprite",id=key,filename=filename,
        assetClass=kind,rooms=[room],depth=-30 if kind=="Wipe" else 1,visible=False,color=color))
    chart["decoLayer"] = True
    chart["events"].extend(events)
    folder.mkdir(parents=True,exist_ok=True)
    with (folder/filename).open("xb") as out:
        out.write(data)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("chart",type=Path)
    p.add_argument("output",type=Path,help="New JSON beside the input chart")
    p.add_argument("kind",choices=CLASSES)
    p.add_argument("id")
    p.add_argument("--source",default="generate",help="generate, reference or a PNG path")
    p.add_argument("--start",type=float,required=True,help="Beats from bar 1 beat 1, starting at 0")
    p.add_argument("--length",type=float,required=True)
    p.add_argument("--room",type=int,choices=range(4),default=3)
    p.add_argument("--color",default="original")
    a=p.parse_args()
    if a.output.parent.resolve()!=a.chart.parent.resolve() or a.output.exists():
        p.error("Use a fresh output next to the draft")
    if SAMPLE.resolve() in a.output.resolve().parents:
        p.error("Work in a new map folder")
    chart=json.loads(a.chart.read_text(encoding="utf-8-sig"))
    attach(chart,a.output.parent/"deco",a.kind,a.id,a.source,a.start,a.length,a.room,a.color)
    with a.output.open("x",encoding="utf-8") as out:
        json.dump(chart,out,ensure_ascii=False,indent=2,allow_nan=False)
