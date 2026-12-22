"""Solace. Python 3 + numpy, scipy, ffmpeg. Rebuild next to song.ogg."""
import json, math, subprocess
from pathlib import Path
import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.signal import find_peaks
root=Path(__file__).resolve().parent
E=[]
def cue(t,kind,**kw):
    t=round(float(t),6)
    assert 0<=t<536
    E.append(dict(bar=int(t//4)+1,beat=round(t%4+1,6),type=kind,**kw))
def move(t,i,x,y,d=0,e='InOutSine'):
    cue(t,'NewWindowDance',y=i,preset='Move',position=[round(float(x),4),round(float(y),4)],easingDuration=round(float(d),6),ease=e)
def curve(i,pts):
    times=[p[0] for p in pts]
    f=PchipInterpolator(times,[p[1:] for p in pts])
    move(times[0],i,*pts[0][1:])
    for a,b in zip(times,times[1:]):
        n=max(3,math.ceil((b-a)*4))
        for j in range(n):
            move(a+(b-a)*j/n,i,*f(a+(b-a)*(j+1)/n),(b-a)/n,'Linear')
def size(t,i,w,h,d=0,anchor=None,e='InOutSine'):
    fields=dict(pivotMode='AnchorEdge',anchorType=anchor) if anchor else {}
    cue(t,'WindowResize',y=i,scale=[w,h],duration=d,ease=e,zoomMode='None',**fields)
def view(t,i,x=50,room=1,d=0,zoom=100):
    cue(t,'SetWindowContent',y=i,contentMode='Room',roomIndex=room,position=[x,50],zoom=zoom,duration=d,ease='OutQuint')
def show(t,i,on=True):
    cue(t,'HideWindow',y=i,show=on,transparent=True,frameless=i==7)
def front(t,i):
    cue(t,'ReorderWindows',order=[7,i]+[n for n in range(1,7) if n!=i]+[0])
def fx(t,end,p,k,d=.25):
    for b,v in [(t,True),(end,False)]:
        cue(b,'SetVFXPreset',rooms=[3],preset=p,enable=v,intensity=k,duration=d,ease='InOutSine')
def glow(t,c,k,d):
    cue(t,'CustomFlash',rooms=[3],background=False,startColor=c,endColor=c,startOpacity=k,endOpacity=0,duration=d,ease='OutCubic')
def text(i,t,end,s,room,sz,y,color,fade):
    cue(t,'FloatingText',id=i,rooms=[room],text=s,textPosition=[50,y],size=sz,anchor='MiddleCenter',color=color,outlineColor='0A1229',mode='FadeOut',fadeOutDuration=fade)
    cue(end,'AdvanceText',id=i)
cue(0,'PlaySong',song=dict(filename='song.ogg',volume=70),bpm=145)
for i in range(8):
    view(0,i,room=3 if not i else 1 if i<=3 else 2 if i<7 else 0)
    if i:
        show(0,i,False)
        cue(0,'RenameWindow',y=i,action='Set',text='solace')
front(0,1)
# A single shared typographic surface. The two outer letters sit close to its edges.
text(1,1,509,'S O L A C E',1,94,50,'E0F8FF',7)
size(0,7,1.6,1.6);move(0,7,50,50)
# The first frame opens out of the lower edge. The low voice remains in motion across cuts.
size(0,1,.34,.23);move(0,1,31,-22);show(0,1)
curve(1,[(0,31,-22),(8,38,34),(18,58,57),(28,65,60),(42,41,46),(55,29,58),(69,51,69),(81,68,51),(92,50,50),(96,50,50)])
for b,w,h,d in [(2,1,.56,12),(22,1,.8,6),(39,1.16,.43,8),(55,1,.65,7),(80,1,1,12)]:
    size(b,1,w,h,d)
# A common image split across two windows. Peel away in X, then return in Y.
def halves(a,mirror):
    def X(x):return 100-x if mirror else x
    for i,x in [(1,25),(2,75)]:
        view(a,i,x);size(a,i,.5,1);move(a,i,50+(x-50)*.367,50)
    show(a,2);front(a,2)
    for i,sign in [(1,-1),(2,1)]:
        x=50+sign*9.175
        curve(i,[(a,x,50),(a+2,50+sign*24,50-sign*10),(a+4,50+sign*16,50+sign*14),
                 (a+6,50+sign*35,50+sign*18),(a+7.5,50+sign*83,50-sign*4)])
        y=50+sign*(95 if mirror else -95)
        curve(i,[(a+8,X(50+sign*25),y),(a+10,X(50+sign*25),50-sign*21),
                 (a+12,X(50+sign*9),50+sign*22),(a+14,50+sign*36,50),(a+16,x,50)])
        size(a+12,i,.5,.61,.75)
        size(a+14,i,.5,1,1.8)
    show(a+16,2,False);view(a+16,1);move(a+16,1,50,50)
    size(a+16,1,1,1);size(a+16,1,.86,1.15,.26);size(a+16.26,1,1,1,.74,e='OutExpo')
    front(a+16,1)
halves(96,False)
# Pulse across the first low-end entry, carrying the lead into the next phrase.
curve(1,[(112,50,50),(120,24,35),(127,49,55),(128,52,48),(132,70,35),(140,45,60),(147,24,45),(152,53,32),(160,76,64),(166,53,70),(176,28,48),(184,39,30),(192,57,51),(207,65,58),(218,48,55),(224,50,50)])
for b,w,h,d in [(115,1,.43,4),(124,1.25,.72,4),(128,1,.55,2),(149,1,.91,6),(168,1,.46,5),(186,1,.7,6),(210,1,1,12)]:size(b,1,w,h,d)
halves(224,True)
curve(1,[(240,50,50),(246,72,62),(251,23,45),(255,53,51),(256,50,50)])
# Three independent strips share room 1. Left and right arrive at different times.
def thirds(a,length,reverse):
    end=a+length
    for i,x in [(1,50),(2,16.667),(3,83.333)]:
        view(a,i,x);size(a,i,.33334,1)
        home=50+(x-50)*.367
        k=i-2 if i>1 else 0
        sign=-1 if i==2 else 1
        start=a+(0 if i==1 else .5+1.25*k)
        move(a,i,home,50);show(a,i)
        pts=[(start,home,50)]
        for j in range(1,int(length-7)):
            b=start+j
            q=(j/16*(1 if not reverse else -1)+[0,0,.333,.667][i])*math.tau
            if b>=end-5:break
            pts.append((b,50+32*math.sin(q),50+26*math.sin(q*(2 if reverse else 1)+math.pi/2)))
        if i!=1:pts.append((end-3.5,50+sign*39,50+sign*16))
        pts.append((end-2,home,50))
        curve(i,pts)
        size(start+2,i,None,.51,.95)
        size(start+6+i,i,None,1,2)
    # The centre absorbs the right crop first. Then restore the remaining third.
    show(end-2,3,False)
    size(end-2,1,.66667,1,1,'LeftEdge','OutQuint');view(end-2,1,66.667,d=1)
    show(end-1,2,False)
    size(end-1,1,1,1,1,'RightEdge','OutQuint');view(end-1,1,50,d=1)
    move(end,1,50,50);size(end,1,1,1);front(end,1)
thirds(256,32,False)
curve(1,[(288,50,50),(292,34,72),(298,19,39),(305,59,27),(311,81,53),(318,48,59),(320,50,50)])
thirds(320,40,True)
curve(1,[(360,50,50),(366,26,30),(371,50,62),(377,75,41),(383,53,47),(384,50,50)])
halves(384,True)
curve(1,[(400,50,50),(410,36,62),(421,26,51),(437,52,38),(451,67,51),(471,48,59),(490,40,51),(506,50,50),(516,50,50),(528,50,114)])
for b,w,h,d in [(402,1,.45,6),(424,1,.65,12),(457,1,.37,12),(493,1,.59,9),(508,.26,.17,9)]:size(b,1,w,h,d)
show(529,1,False)
# Independent countervoices. The treble can cross a scene boundary while bass rests.
def voice(i,pts,w,h):
    start=pts[0][0]
    size(start,i,w,h);curve(i,pts);show(start,i);show(pts[-1][0],i,False)
    return (start,pts[-1][0])
lanes={
4:[voice(4,[(31,-22,26),(39,18,30),(53,78,76),(67,84,41),(76,46,24),(90,12,67),(102,35,80),(116,59,20),(130,108,65),(132,132,68)],.39,.21),
voice(4,[(136,28,-42),(140,22,21),(148,64,79),(158,84,24),(165,54,16),(174,16,53),(187,70,81),(199,111,32),(201,130,23)],.47,.3),
voice(4,[(217,-40,72),(224,23,74),(231,63,22),(239,86,55),(247,65,82),(259,17,29),(268,49,17),(281,85,67),(299,29,77),(310,7,30),(316,-43,31)],.45,.22),
voice(4,[(318,145,84),(321,82,79),(329,21,84),(336,22,18),(344,82,21),(355,92,62),(368,16,74),(379,74,23),(392,20,34),(409,76,64),(427,51,130)],.41,.28)],
5:[voice(5,[(67,126,81),(78,70,74),(92,27,19),(108,14,75),(121,62,29),(132,91,62),(145,28,68),(151,12,33),(163,64,72),(174,79,44),(185,32,-35)],.33,.38),
voice(5,[(232,78,132),(236,80,76),(251,14,63),(262,82,19),(277,32,72),(293,61,20),(311,90,56),(322,20,23),(336,80,78),(352,38,18),(363,21,56),(378,83,77),(385,122,65)],.35,.42)],
6:[voice(6,[(115,51,140),(124,52,77),(130,21,43),(145,79,24),(154,62,82),(159,52,124)],.6,.19),
voice(6,[(253,116,12),(258,71,24),(270,28,75),(279,74,51),(284,133,65)],.55,.17),
voice(6,[(308,-26,29),(319,31,18),(326,83,50),(339,44,82),(351,12,42),(366,73,19),(375,53,135)],.58,.18)]}
# A staggered edge sweep across the last part of the first drop.
move(161,6,-18,42)
cue(161,'NewWindowDance',y=6,preset='Wrap',position=[-18,42],angle=12,speed=13,amplitude=35,frequency=.08,easingDuration=0,samePresetBehavior='Reset',ease='Linear')
show(161,6);size(161,6,.45,.26);size(182,6,.32,.15,3);show(185,6,False)
lanes[6].append((161,182))
for b,c,k,d in [(0,'09152B',27,12),(46,'1D3949',21,14),(88,'223C62',33,8),(125,'271940',38,3),(159,'173F51',26,9),(188,'0C172C',18,4),(218,'2B2854',31,6),(253,'47223F',37,3),(283,'341C44',28,8),(316,'182D51',36,4),(351,'392344',26,7),(380,'183945',22,4),(425,'161F36',17,15),(484,'0D172F',12,12),(507,'0D172F',0,15)]:
    cue(b,'CustomFlash',rooms=[3],background=True,endColor=c,endOpacity=k,duration=d,ease='InOutSine')
fx(0,502,'Vignette',52,8)
fx(5,86,'Rain',17,8)
fx(191,218,'Rain',24,3)
fx(402,498,'Rain',18,7)
for b in [96,128,160,224,256,288,320,360,384]:
    fx(b-1,b+.5,'RadialBlur',32,.28)
    glow(b,'B1ECFF',13,1.5)
for b in [103,231,391,282,354]:
    fx(b,b+.65,'WavyRows',29)
    fx(b+.3,b+1.15,'Aberration',69)
for b in [112,240,286,358,400]:
    fx(b-.2,b+1,'Bloom',17,.35)
    front(b,1)
for b in [127,255,319]:
    fx(b,b+.5,'GlitchObstruction',21,.08)
    fx(b+.45,b+.96,'Mosaic',32,.1)
# Detect attacks in three bands on the encoded recording. Curves keep playing while sizes change.
raw=subprocess.check_output(['ffmpeg','-loglevel','error','-i',str(root/'song.ogg'),'-ac','1','-ar','16000','-f','f32le','-'])
x=np.frombuffer(raw,'<f4')
frames=np.lib.stride_tricks.sliding_window_view(x,1024)[::80]
bands=[]
for part in np.array_split(frames,64):
    spectrum=np.log1p(np.abs(np.fft.rfft(part*np.hanning(1024))))
    bands.extend(np.stack([spectrum[:,l:h].mean(1) for l,h in [(2,10),(15,106),(245,470)]],axis=1))
flux=np.maximum(0,np.diff(bands,axis=0))
for j in range(3):
    v=flux[:,j]
    limit=np.percentile(v,99.6)
    peaks=find_peaks(v,height=np.percentile(v,[93,94,96][j]),distance=[87,103,71][j])[0]
    last=-10
    for k in peaks:
        t=round((k*.005+.032)*145/60,5)
        if t-last<[1.7,2.1,1.55][j] or t>433:continue
        i=4+j
        if not any(a+.25<t<b-1.45 for a,b in lanes[i]):continue
        last=t
        power=min(1,float(v[k]/limit))
        if j==0:
            size(t,i,round(.45+power*.44,3),.22,.21,e='OutCubic')
            size(t+.21,i,.41,.25,1.06)
            if power>.55:glow(t,'84DFDA',round(3+power*5),1.14)
        elif j==1:
            size(t,i,.34,round(.3+power*.5,3),.34,e='OutCubic')
            size(t+.34,i,.39,.27,1.03)
            if power>.9:fx(t,t+.5,'Noise',19,.12)
        else:
            size(t,i,round(.48+power*.33,3),.19,.18,'LeftEdge' if int(t)%2 else 'RightEdge')
            size(t+.18,i,.45,.19,.92)
            if power>.83:fx(t,t+.4,'JPEG',21,.08)
E.sort(key=lambda e:(e['bar'],e['beat']))
assert all(e.get('rooms')==[3] for e in E if e['type'] in ('CustomFlash','SetVFXPreset'))
assert all(e['y']!=0 for e in E if e['type'] in ('NewWindowDance','WindowResize'))
doc=dict(title='Solace',beatsPerBar=4,offsetMs=0,primaryBackdrop=True,smoothMoves=False,events=E)
# Studio owns the timed Jizura cues. A motion rebuild must not discard them.
chart = root / 'chart.json'
if chart.exists():
    previous = json.loads(chart.read_text(encoding='utf-8-sig'))
    if 'techniques' in previous:
        doc['techniques'] = previous['techniques']
chart.write_text(json.dumps(doc,ensure_ascii=False,separators=(',',':')).replace('},{"bar"', '},\n{"bar"'),encoding='utf8')
