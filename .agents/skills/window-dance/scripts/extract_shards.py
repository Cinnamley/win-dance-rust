"""Extract reference-only window cues, expanding tags in player dispatch order."""
import json
from pathlib import Path
from collections import defaultdict, Counter
from hashlib import sha256

from study import SAMPLE, timeline
src = SAMPLE / "chart.json"
out = Path(__file__).resolve().parents[1] / 'references/shards'
out.mkdir(exist_ok=True)
raw = src.read_bytes()
chart = json.loads(raw)
events = chart['events']
meter = chart['beatsPerBar']
bpm = next(e['bpm'] for e in events if e['type']=='PlaySong')
assert (meter,bpm)==(8,180)
def beat(bar, step):
    return round((bar-1)*meter+step-1, 7)
def clock(b):
    return round(chart.get('offsetMs',0)/1000 + b*60/bpm, 6)
windows = {'NewWindowDance','WindowResize','HideWindow','SetWindowContent','ReorderWindows'}
fx = {'CustomFlash','SetVFXPreset','MoveCamera','InvertColors','FlipScreen'}
stream, calls = timeline(chart)
stream = [r for r in stream if events[r[1]]["type"] in windows | fx]
clips=[
 ('01-cross-halves',(18,7),(21,5)),
 ('02-stagger-orbit',(34,6),(37,1)),
 ('03-slice-fan',(39,1),(40,6)),
 ('04-break-rejoin',(43,4),(44,8)),
 ('05-corner-rebound',(45,2),(46,1)),
 ('06-third-panels',(46,3.5),(47,1)),
 ('07-swap-crops',(79,3),(85,4)),
 ('08-break-variation',(87,4),(88,8)),
 ('09-third-variation',(90,3.5),(91,1))]
index=[]
for name,start,stop in clips:
    a,z=beat(*start),beat(*stop)
    cues=[]; tracks=defaultdict(list); prior={}
    for b,i,path in stream:
        if b>=z:break
        e=events[i]
        track=str(e.get('y',0)) if e['type'] in windows-{'ReorderWindows'} else 'global'
        r=dict(db=round(b-a,7),sec=clock(b),sourceIndex=i,via=list(path),
               event={k:v for k,v in e.items() if k not in ('tag','bar','beat')})
        if b<a:
            if e['type'] in windows:
                prior[(track,e['type'])]=r
            continue
        tracks[track].append(len(cues))
        cues.append(r)
    info=dict(name=name,start=start,stopExclusive=stop,fromSec=clock(a),toSec=clock(z),
              count=len(cues),types=dict(Counter(c['event']['type'] for c in cues)))
    index.append(info)
    data=dict(**info,trackIndices=dict(tracks),lastCommandsOnly=list(prior.values()),
              calls=[dict(db=round(b-a,7),sourceIndex=i,tag=t) for b,i,t in sorted(calls) if a<=b<z],cues=cues)
    (out/(name+'.json')).write_text(json.dumps(data,ensure_ascii=False,separators=(',',':')).replace('{"db":','\n{"db":'),encoding='utf8')
    print(name,clock(a),clock(z),len(cues))
(out/'index.json').write_text(json.dumps(dict(source='assets/still-shining/chart.json',sha256=sha256(raw).hexdigest(),bpm=bpm,meter=meter,clips=index),indent=2),encoding='utf8')
