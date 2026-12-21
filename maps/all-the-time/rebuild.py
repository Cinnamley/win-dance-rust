"""Regenerate the ALL THE TIME map from the beat positions in this file.

Use zero-based beats throughout. Beat 24 is the first synth hit (7.907 s),
88 and 216 are the two breaks, and beat 504 is the final vocal cut.
"""
import json
import math
from pathlib import Path

BPM = 184
OFFSET_MS = 81
BARSIZE = 4
END = 169.273
CHART = Path(__file__).with_name("chart.json")
INK, WINE, BLUE, PLUM = "090815", "360A20", "072033", "211534"
RED = "FF1329"
PAPER, ROSE, ICE, LILAC = "FFF6E9", "FF547C", "78F5FF", "D3BDFF"
events = []


def cue(t, kind, **fields):
    bar, beat = divmod(round(t, 5), BARSIZE)
    events.append(dict(bar=int(bar) + 1, beat=round(beat + 1, 5), type=kind, **fields))


def move(t, slot, x, y, d=0, ease="InOutSine", **fields):
    cue(t, "NewWindowDance", y=slot, preset="Move", position=[round(x, 3), round(y, 3)],
        easingDuration=round(d, 5), ease=ease, **fields)


def size(t, slot, w, h, d=0, ease="InOutSine"):
    cue(t, "WindowResize", y=slot, scale=[w, h], zoomMode="Fit", duration=d, ease=ease)


def name(t, slot, text):
    cue(t, "RenameWindow", y=slot, action="Set", text=text)


def front(t, *slots):
    order = [7, *slots] + [i for i in range(1, 7) if i not in slots] + [0]
    assert sorted(order) == list(range(8))
    cue(t, "ReorderWindows", order=order)


def enter(t, slot, x, y, w, h, title="", d=1.5):
    # Native clients have a minimum width. Open vertically from a slim frame.
    name(t, slot, title)
    move(t, slot, x, y)
    size(t, slot, min(.47, w) if d else w, .14 if d else h)
    cue(t, "HideWindow", y=slot, show=True, transparent=True, frameless=False)
    if d:
        size(t, slot, w, h, d, "OutCubic")


def leave(t, *slots, d=0):
    for slot in slots:
        if d:
            size(t, slot, .31, .14, d, "InCubic")
        cue(t + d, "HideWindow", y=slot, show=False)


def frame(t, slot, x, y, w, h, d, ease="InOutSine"):
    move(t, slot, x, y, d, ease)
    size(t, slot, w, h, d, ease)


def arc(t, slot, keys, **fields):
    """Cubic Hermite through (beat, x, y) points, resting only at the ends."""
    tangents = [(0, 0)]
    for a, b in zip(keys, keys[2:]):
        tangents.append(tuple((b[k] - a[k]) / (b[0] - a[0]) for k in (1, 2)))
    tangents.append((0, 0))
    for i, (a, b) in enumerate(zip(keys, keys[1:])):
        length = b[0] - a[0]
        steps = math.ceil(length * 4)
        for j in range(1, steps + 1):
            u = j / steps
            mix = u * u * (3 - 2 * u)
            p = [a[k + 1] * (1 - mix) + b[k + 1] * mix
                 + length * u * (1 - u) * ((1 - u) * tangents[i][k] - u * tangents[i + 1][k])
                 for k in (0, 1)]
            move(t + a[0] + (j - 1) * length / steps, slot, *p, length / steps, "Linear", **fields)


def shade(t, color, opacity, d):
    cue(t, "CustomFlash", rooms=[3], background=True, endColor=color, endOpacity=opacity,
        duration=d, ease="InOutSine")


def hit(t, color, power=24, d=1.4):
    cue(t, "CustomFlash", rooms=[3], background=False, startColor=color, endColor=color,
        startOpacity=power, endOpacity=0, duration=d, ease="OutCubic")


def fx(a, b, preset, intensity, d=.25):
    for t, enabled in [(a, True), (b, False)]:
        cue(t, "SetVFXPreset", rooms=[3], preset=preset, intensity=intensity,
            enable=enabled, ease="InOutSine", duration=d)


def photo(t, x, y):
    cue(t, "RandomImage", rooms=[3], position=[x, y], duration=8, source="pictures")


cue(0, "PlaySong", song={"filename": "song.ogg", "volume": 70}, bpm=BPM)
# Room 1 is empty for transparent native frames. The frameless type in room 0
# travels above them, independent of the full-screen effects in room 3.
for slot in range(8):
    cue(0, "SetWindowContent", y=slot, contentMode="Room",
        roomIndex=3 if slot == 0 else 0 if slot == 7 else 1)
front(0, 1)
move(0, 7, 50, 50)
size(0, 7, 1.62, 1.62)
for start, stop in [(5, 89.85), (100.5, 104.4), (114.5, 217.65),
                    (228.5, 232.4), (242.5, 444), (498.5, 505.25)]:
    cue(start, "HideWindow", y=7, show=True, transparent=True, frameless=True)
    leave(stop, 7)


# Rounded advances at size 100, measured with the same ab_glyph fonts and
# 1.24 scale as engine/src/text.rs. No system font lookup during regeneration.
CHARS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ ',.?!-"
SEGOE = dict(zip(CHARS, (
    50, 58, 45, 58, 50, 36, 58, 56, 26, 26, 52, 26, 85, 56, 57, 58, 58, 37, 41, 36, 56, 51, 74, 51, 50, 45,
    66, 60, 58, 69, 50, 48, 66, 71, 30, 42, 60, 48, 89, 74, 71, 57, 71, 61, 52, 55, 67, 62, 94, 61, 57, 57,
    26, 27, 25, 25, 41, 30, 38)))
IMPACT = dict(zip(CHARS, (
    51, 53, 50, 53, 52, 29, 53, 53, 28, 28, 49, 28, 78, 53, 52, 53, 53, 36, 48, 31, 53, 44, 68, 44, 46, 36,
    52, 56, 56, 56, 42, 40, 56, 56, 29, 34, 55, 39, 73, 55, 56, 51, 56, 55, 53, 47, 56, 53, 83, 49, 48, 40,
    18, 19, 17, 19, 53, 27, 30)))


# One reveal for each onset. Anchor the complete line at the left edge so that
# existing words stay in place. A hard cut replaces the word on each attack.
text_id = 0
word_count = 0


def line(times, end, words, *, y=50, point=48, color=PAPER, accent=None,
         flash=False, cuts=False, cap=1, fade=.22, vocal=True):
    global text_id, word_count
    tokens = words.split()
    assert len(tokens) == len(times) and all(a < b for a, b in zip(times, times[1:] + [end])), words
    text_id += 1
    word_count += len(tokens) if vocal else 0
    if cap:
        for i, t in enumerate(times):
            name(t, cap, " ".join(tokens[:i+1]))
        name(end, cap, "")
    widths = IMPACT if flash else SEGOE
    width = max(sum(widths[c] for c in row) for row in (tokens if cuts else [words])) / 100
    point = min(point, math.floor(610 / width))
    x = 50 if cuts else round(50 - width * point / 14.08, 2)
    if accent:
        tokens[-1] = f"<color=#{accent}>{tokens[-1]}</color>"
    fade = min(fade, (end - times[-1]) * .45)
    cue(times[0], "FloatingText", rooms=[0], id=text_id, text=("\n" if cuts else "/ ").join(tokens),
        textPosition=[x, y], size=point, anchor="MiddleCenter" if cuts else "MiddleLeft",
        color=color, outlineColor=INK, font="Flash" if flash else "Default",
        mode="FadeOut" if fade else "HideAbruptly", fadeOutDuration=round(fade, 5))
    for t in times[1:] + [end - fade]:
        cue(t, "AdvanceText", id=text_id)


def hook(b, end, color=ROSE, cap=1, clipped=False):
    # The pickup follows the downbeat by an eighth note. In the fifth sample
    # a breath replaces "all", so don't fill that gap with the uncut loop.
    line([b+.5, b+1, b+1.5, b+2, b+2.5], end, "You know I do it",
         y=64, point=45, cap=cap)
    tail = "THE TIME" if clipped else "ALL THE TIME"
    times = [b+3.5, b+3.83] if clipped else [b+3, b+3.5, b+3.83]
    line(times, end, tail, y=43, point=88, color=color, flash=True, cap=None)
    for i, t in enumerate(times):
        name(t, cap, "You know I do it " + " ".join(tail.lower().split()[:i+1]))


def pickup(b, end, cap, color):
    line([b+.5, b+1, b+1.5], end, "You know I", point=88, flash=True, cuts=True,
         cap=cap, color=color, fade=.1)


def chorus(b, lead, color):
    # The second take is 64 beats later. Leave room for the consonants before
    # the kick, especially the pickups into "I took" and "I just".
    def sing(offsets, stop, words, **opts):
        line([b+n for n in offsets], b+stop, words, cap=lead, **opts)

    sing([0, 1, 2, 2.55, 3, 3.55, 4.12], 7.9, "I don't get the point of asking", accent=color)
    sing([7.92, 9, 9.88, 12, 12.46], 16.82, "God for something that I", y=60, point=40)
    sing([13.32, 14.26], 16.82, "don't deserve", y=42, point=66, flash=True, color=color)
    sing([16.88, 17.96, 18.92, 19.88, 21, 21.53, 22.1, 23.86],
         25.15, "I think I laughed a bit too hard", accent=color)
    sing([25.18, 25.94, 26.48, 27.06], 27.92, "I think it hurt", point=68, flash=True, accent=color)
    sing([27.94, 28.92, 29.9, 30.8, 32.9, 33.66, 34.5],
         35.9, "I took the mirrors out my house", accent=color)
    sing([35.94, 36.86, 37.85, 38.72, 40.92, 41.37, 41.96, 42.48],
         44.88, "I just can't stand to make it worse", accent=color)
    sing([44.92, 45.92, 46.86, 47.94, 48.6, 49.95, 50.55, 51],
         52.93, "I just can't look her in the eye", accent=color)
    sing([52.96, 53.94, 54.86, 55.9, 56.88], 61.94, "I just can't keep my", y=61, point=42)
    sing([57.7, 59.25, 59.88], 61.94, "promise to her", y=43, point=65, flash=True, color=color)


def vocals():
    # The title is part of the instrumental intro only.
    line([5], 22, "Femtanyl", y=64, point=29, color=LILAC, cap=None, fade=2, vocal=False)
    line([8, 12, 16], 24, "ALL THE TIME", y=47, point=88, flash=True,
         accent=ROSE, fade=1.5, vocal=False)

    hook(28, 36.7)
    hook(44, 51.5, ICE, 2)
    hook(56, 61, ROSE)
    hook(64, 68.95, ICE, 2)
    line([69], 70.4, "do", point=91, color=ICE, flash=True, cap=2)
    hook(76, 81.5, ROSE, clipped=True)
    hook(84, 89.85, ICE, 2)
    for b, color in [(100, ROSE), (228, ICE)]:
        pickup(b, b+2.4, 1, PAPER)
        pickup(b+2, b+4.4, 2, color)
        pickup(b+14, b+16.35, 2, PAPER)
        hook(b+16, b+20, color)

    # Vocoder, then the shouted answer. Use the recorded breaks between words.
    line([120, 121, 122.33, 124], 129.85, "Brand new bodily fluid", y=61, point=45)
    line([126.38, 126.75, 127.17], 129.85, "on the carpet", y=43, flash=True,
         point=68, color=ICE, cap=2)
    line([132, 132.48, 133.32, 134, 134.52, 135], 136, "Can't find the air to breathe", accent=ICE)
    line([136, 137, 138, 139.4, 140, 141, 142, 143], 145,
         "I'm too scared to move from this spot", accent=ROSE, cap=2)
    line([148, 148.75, 149.42, 151, 152], 153, "I can't remember my name", accent=ROSE)
    line([153, 153.63, 154.42, 155, 156], 160, "What the fuck is wrong", y=61, accent=ROSE)
    line([157.36, 158.5, 159], 160, "with this image?", y=42, color=ROSE, point=68, flash=True, cap=2)
    line([160, 161, 165.45, 166.15, 166.85, 167.49, 168], 169,
         "You look like you've seen a ghost", accent=ICE, cap=2)
    line([169, 170, 171, 171.54, 172, 173, 174.36, 175, 176], 178.75,
         "Passed out in a pool of my own sick", accent=ROSE)
    for b, cap, color in [(180, 1, ROSE), (188, 2, ICE)]:
        line([b, b+.42, b+1, b+1.53, b+2, b+2.35, b+2.6, b+3, b+4],
             b+5.8, "I don't think I'll make it to the phone", accent=color, cap=cap)
    for b, end in [(196, 200), (204, 208), (208, 212.5)]:
        line([b, b+.5, b+1, b+1.5, b+2, b+2.36, b+2.64, b+3],
             end, "I- I- think I'll make it to the", flash=True, point=54, fade=.1)
    hook(212, 217.65, ICE)

    # Keep the cut before "last" silent, then let the backing sample answer.
    for b in [248, 256, 264, 272, 280, 288, 304]:
        end = b+8 if b < 288 else (303 if b == 288 else 311.95)
        line([b, b+.9, b+1.95, b+3, b+3.5], end, "I'll change face and my",
             point=39, y=61, color=PAPER)
        if b in (256, 272):
            line([b+6], end, "name", point=74, y=42, color=ICE, flash=True, cap=None)
            name(b+6, 1, "I'll change face and my name")
            line([b+6, b+6.5, b+7, b+7.5, b+7.83], b+9.25, "do it all the time",
                 y=22, point=27, color=LILAC, cap=None)
        elif b == 304:
            line([310], 311.95, "last", point=74, y=42, color=LILAC, flash=True, cap=None)
            name(310, 1, "I'll change face and my last")
        else:
            off = 6 if b in (248, 264) else 4
            times = [b+off, b+off+1.46]
            words = "last name"
            if b == 288:
                times += [295, 296]
                words += " for you"
            line(times, end, words, point=76, y=42, color=LILAC if b < 288 else ICE,
                 flash=True, cap=None)
            for i, t in enumerate(times):
                name(t, 1, "I'll change face and my " + " ".join(words.split()[:i+1]))

    for b in (287, 311):
        line([b, b+.5], b+1, "I- I-", y=23, point=32, color=ICE, cap=None, fade=.1)

    chorus(312, 1, ICE)
    line([374, 374.5, 375, 375.5, 375.83], 376.65, "do it all the time",
         y=39, color=ROSE, flash=True, point=46)
    chorus(376, 2, ROSE)
    line([438, 438.56, 439.72], 444, "So I won't", color=ROSE, flash=True, point=95, cap=2)
    pickup(498, 500.4, 2, ICE)
    hook(500, 505, ROSE)


def opening():
    # A single frame focuses the credit, then the synth splits it along the seam.
    shade(0, INK, 78, 7)
    fx(0, 501, "Grain", 42, 3)
    fx(2, 501, "Vignette", 100, 3)
    enter(2, 1, 50, 50, 1.37, .95, "Femtanyl", d=9)
    size(13, 1, 1.56, 1.16, 10)
    size(3, 7, 1.8, 1.8, 20)
    shade(24, WINE, 86, 1)
    hit(24, RED)
    frame(24, 1, 26, 50, .86, 1.35, 4, "OutQuart")
    enter(25, 2, 50, 50, .86, 1.35, d=3)
    move(25, 2, 74, 50, 3, "OutQuart")
    size(24, 7, 1.62, 1.62, 4)
    photo(32, 26, 50)
    # The two frames pass on opposite sides of the lettering.
    for slot, sign in [(1, 1), (2, -1)]:
        arc(33, slot, [(0, 50-24*sign, 50), (5, 50, 50+19*sign), (11, 50+24*sign, 50)])
        size(33, slot, .93, .69, 5)
        size(38, slot, .85, 1.32, 6)
    front(38, 2)
    shade(40, BLUE, 83, 1)
    hit(40, ICE, 29)
    size(40, 7, 1.78, 1.78, .55, "OutCubic")
    size(40.55, 7, 1.62, 1.62, 2.5)
    move(44, 7, 47, 50, 6)
    move(50, 7, 50, 50, 6)
    # Four-on-the-floor comes in at 40. Trade the foreground on the kick.
    for b, slot, x, y, w, h in [
        (44, 1, 62, 48, 1.25, 1.28), (46, 2, 27, 45, .76, .73),
        (48, 1, 52, 69, 1.51, .53), (49, 2, 64, 17, 1.15, .42),
        (51, 2, 36, 17, 1.06, .42), (52, 1, 67, 68, .92, .73),
        (54, 2, 50, 19, 1.54, .46), (55, 1, 50, 70, 1.54, .46),
    ]:
        front(b, slot)
        frame(b, slot, x, y, w, h, 1, "OutCubic")
    hit(56, ICE, 16)
    # A pair of delayed frames peels away from the two horizontal panels.
    for slot, y, x in [(3, 70, 23), (4, 19, 77)]:
        enter(58, slot, 50, y, 1.54, .46, d=0)
        frame(58, slot, x, y, .67, .46, 6)
    frame(58, 1, 64, 70, 1.07, .46, 6)
    frame(58, 2, 36, 19, 1.07, .46, 6)
    photo(64, 36, 19)
    front(64, 2, 4)
    shade(68, PLUM, 85, 5)
    for slot, x, y in [(1, 72, 49), (2, 28, 49), (3, 28, 49), (4, 72, 49)]:
        frame(69, slot, x, y, .86, 1.3, 6)
    leave(75, 3, 4)
    front(76, 1)
    for slot, x in [(1, 44), (2, 56)]:
        frame(76, slot, x, 50, 1.34, 1.08, 7)
        frame(83, slot, 50, 50, .77, .78, 4, "InOutCubic")
        size(87, slot, .39, .86, .9, "InCubic")


def impact(t, slot, peak, rest, attack=.5, release=1):
    """Expand on a bass attack and resolve before the next sweep."""
    size(t, slot, *peak, attack, "OutCubic")
    size(t+attack, slot, *rest, release, "InOutSine")


def breaks():
    # The kick is a wide frame, the snare a narrow vertical one. Their
    # accents come from different hits in the break, including the 2.5s.
    for t, w, h, d, ease in [(0, 1.69, 1.32, .34, "OutQuart"),
                            (.42, .47, 1.37, .49, "InCubic"),
                            (1, .72, .66, .72, "OutCubic")]:
        cue(t, "WindowResize", tag="win", y=1, scale=[w, h], zoomMode="Fit",
            duration=d, ease=ease)

    for b in (88, 216):
        side = 1 if b == 88 else -1
        cue(b, "TagAction", Tag="win", Action="Run")
        front(b, 1)
        hit(b, RED, 40, 1.23)
        shade(b, WINE if side > 0 else BLUE, 88, .5)
        fx(b, b+.9, "RadialBlur", 62, .16)
        shade(b+8, PLUM, 83, .55)
        hit(b+8, ICE, 20, .8)
        shade(b+16, BLUE if side > 0 else WINE, 88, .9)
        hit(b+16, RED, 34, 1)
        hit(b+24, RED, 28, .8)

        def strike(offset, slot, x, y, w, h, duration):
            front(b+offset, slot)
            frame(b+offset, slot, 50+side*(x-50), y, w, h, duration, "OutQuart")

        # Let the title bar arrive at the kick, then stretch across the stage.
        move(b+1, 1, 50-24*side, 39, 1.8, "InOutCubic")
        strike(3, 1, 49, 33, 1.55, .49, 1)
        strike(4, 1, 70, 49, .91, 1.28, 1.8)
        strike(7, 1, 50, 65, 1.51, .61, .96)
        strike(8, 1, 34, 54, 1.1, 1.15, 1.7)
        strike(11, 1, 48, 28, 1.45, .68, 1.5)
        strike(14, 1, 50, 49, .72, 1.48, 1.6)

        size(b, 2, .55, .8, .9)
        strike(1, 2, 74, 50, .65, 1.4, 1.18)
        strike(2.5, 2, 66, 71, .9, .5, .92)
        strike(5, 2, 33, 66, 1.02, .7, 1.46)
        strike(6.5, 2, 26, 48, .57, 1.39, 1.05)
        strike(9, 2, 49, 36, 1.49, .55, 1.25)
        strike(10.5, 2, 73, 44, .75, 1.15, 1.37)
        strike(13, 2, 68, 53, .95, .53, 1.2)
        strike(14.5, 2, 50, 50, 1.52, .63, 1.35)
        photo(b+3, 68 if side > 0 else 32, 70)

    # Three sustained lines weave through the two percussion windows.
    # Each takes a different route and lands in its own column.
    for slot, t, w, h, route in [
        (3, 89.5, .52, .6, [(0, 27, 40), (3, 51, 74), (6.5, 80, 46),
                            (9, 51, 24), (12.5, 19, 52), (14.5, 50, 64)]),
        (4, 91, .63, .45, [(0, 49, 33), (3.5, 23, 23), (7, 52, 50),
                           (10, 79, 34), (13, 66, 28)]),
        (5, 93, .51, .76, [(0, 33, 66), (3, 60, 64), (6, 24, 49),
                            (8.5, 58, 26), (11, 81, 48)]),
    ]:
        enter(t, slot, *route[0][1:], w, h, d=.64)
        arc(t, slot, route)
    move(96, 7, 48, 81, 3)
    move(100, 7, 52, 81, 4)
    move(105, 7, 50, 50, 6)
    # Hit the individual drum slices before the shutters sweep shut.
    for slot, offset, y in [(1, 0, 26), (2, .5, 68), (3, 1, 49), (4, 2.5, 28), (5, 3, 64)]:
        x = 18+16*(slot-1)
        frame(104+offset, slot, x, y, .52, .65, 1, "OutCubic")
        frame(108+(5-slot)*.23, slot, x, 48, .51, 1.48, .81, "OutQuart")
        frame(110+(slot-1)*.2, slot, 100-x, 48, .51, 1.48, 1.68, "InOutCubic")
        frame(112.5, slot, 50, 50, .94, .91, 1.5, "InOutCubic")
    for t, slot in [(105, 3), (106.5, 4), (107, 5), (109, 2), (110.5, 3), (112, 1)]:
        front(t, slot)
    leave(114, 3, 4, 5)
    impact(114, 1, (1.64, 1.24), (1.4, 1.05), .32, 1.5)
    frame(115, 2, 50, 50, 1.4, 1.05, 1.4, "OutQuart")

    # A bass break behind the voice. The two rails stay at the edges while
    # the soloist and its delayed shadow draw a tilted figure eight.
    for slot, t, w, h, route in [
        (3, 216.5, .42, .74, [(0, 50, 50), (2.5, 19, 59), (6.5, 23, 28),
                              (10, 74, 28), (13, 80, 54), (15.5, 75, 48)]),
        (4, 217, .67, .42, [(0, 26, 50), (3, 56, 76), (7, 78, 52),
                            (9, 44, 32), (12, 24, 58), (15, 25, 48)]),
        (5, 218, .52, .51, [(0, 50, 48), (2, 23, 70), (5, 24, 31),
                            (8, 74, 70), (11, 74, 28), (14, 45, 50)]),
        (6, 218.5, .47, .48, [(0, 50, 48), (2, 23, 70), (5, 24, 31),
                              (8, 74, 70), (11, 74, 28), (13.5, 55, 50)]),
    ]:
        enter(t, slot, *route[0][1:], w, h, d=.55)
        arc(t, slot, route)
    for slot, x, y, lag in [(1, 75, 72, 0), (2, 25, 72, 1), (3, 75, 48, .5),
                            (4, 25, 48, 1.5), (5, 75, 24, 2), (6, 25, 24, 2.5)]:
        frame(232+lag, slot, x, y, .81, .52, 1.16, "OutCubic")
        # Each row folds on a different transient.
        t = {72: 235, 48: 236, 24: 237}[y]
        frame(t, slot, 50, y, 1.5, .37, .95, "InCubic")
        frame(t+1, slot, 100-x, y, .8, .58, 1.3, "OutQuart")
        frame(239.5, slot, 50, 50, .78, .8, 2, "InOutCubic")
    for t, slot in [(232, 1), (233, 2), (234.5, 6), (235, 1), (236, 4), (237, 5), (239, 2)]:
        front(t, slot)
    leave(241.6, 3, 4, 5, 6)
    frame(242, 1, 50, 50, 1.4, 1.05, 1.3, "OutQuart")
    frame(243, 2, 50, 50, 1.4, 1.05, .9, "OutQuart")
    shade(244, INK, 80, 1)


def verse():
    # Sparse vocoder: one speaker on each side. The title bars take turns
    # leading the two lines, then close around the empty beat after "spot".
    shade(120, INK, 82, 1)
    frame(120, 1, 29, 50, .96, 1.26, 4, "OutCubic")
    frame(120, 2, 71, 50, .96, 1.26, 4, "OutCubic")
    move(120, 7, 45, 51, 4)
    move(124, 7, 55, 49, 5)
    front(126, 2)
    move(129, 7, 50, 50, 3)
    frame(128, 1, 50, 50, 1.46, 1.08, 4)
    frame(128, 2, 50, 25, 1.02, .32, 4)
    front(132, 1)
    frame(133, 1, 50, 70, 1.02, .32, 4)
    frame(133, 2, 50, 50, 1.46, 1.08, 4)
    front(136, 2)
    photo(136, 50, 50)
    shade(136, WINE, 85, 8)
    frame(140, 1, 50, 50, .69, .68, 5)
    frame(140, 2, 50, 50, .69, .68, 5)
    # The shouted phrases open the stack like shutters around the middle.
    hit(148, RED, 30)
    fx(148.9, 149.55, "RadialBlur", 47, .14)
    hit(151, ICE, 19, .9)
    front(148, 1)
    for i, (x, y) in enumerate([(73, 69), (27, 18), (27, 69), (73, 18)], 1):
        t = 148+(i-1)*.5
        if i > 2:
            enter(t, i, 50, 50, .69, .68, d=0)
        frame(t, i, x, y, .86, .45, 2.1, "OutCubic")
    for slot, x in [(1, 27), (2, 73), (3, 73), (4, 27)]:
        move(156, slot, x, 69 if slot % 2 else 18, 7)
    shade(160, BLUE, 86, 4)
    front(160, 2)
    photo(162, 73, 19)
    frame(164, 1, 50, 49, 1.53, 1.25, 5)
    frame(164, 2, 50, 49, 1.39, 1.02, 5)
    for slot, x in [(3, 78), (4, 22)]:
        frame(164, slot, x, 49, .6, 1.45, 5)
        frame(169, slot, 50, 49, 1.39, 1.02, 6)
    front(169, 1)
    leave(175, 3, 4)
    hit(176, ICE, 18)
    # Narrow the panels before the crossing in the gap between "phone" samples.
    for slot, sign in [(1, 1), (2, -1)]:
        frame(176, slot, 50, 45+25*sign, 1.47, .52, 4)
        size(180, slot, .8, .52, 5)
        arc(184.5, slot, [(0, 50, 45+25*sign), (1.9, 50+21*sign, 45),
                          (4, 50, 45-25*sign)])
        size(188.5, slot, 1.36, .52, 4)
    front(186, 2)
    shade(188, PLUM, 87, 5)
    # Bass turns syncopated here (0, 1.5, 3). Break the stack into six
    # separate lanes and exchange the foreground on the chopped vowels.
    for slot, start, x, y in [(3, 193.5, 21, 59), (4, 195, 71, 26),
                              (5, 196, 64, 69), (6, 197.5, 34, 31)]:
        enter(start, slot, x, y, .54, .52, d=.65)
    for b, slot, x, y, w, h, d in [
        (193.5, 1, 35, 38, 1.03, .95, 1.3), (195, 2, 65, 60, 1.03, .98, 1.25),
        (196, 1, 24, 49, .72, 1.31, 1), (197.5, 2, 76, 49, .76, 1.33, 1.1),
        (199, 3, 74, 68, .77, .66, 2.2), (200, 4, 27, 65, .81, .81, 1.9),
        (201.5, 1, 49, 55, 1.57, .61, 1.45), (203, 2, 40, 47, 1.18, .71, 1),
        (204, 5, 24, 35, .59, .79, 1.45), (204.5, 6, 71, 69, .71, .63, 1.7),
        (205.5, 1, 73, 40, .7, .76, 1.35), (207, 2, 46, 65, 1.38, .76, 1),
    ]:
        front(b, slot)
        frame(b, slot, x, y, w, h, d, "OutCubic")
    for j, slot in enumerate((3, 6, 4, 2, 5, 1)):
        t = [208, 209.5, 211, 212, 212.5, 213.5][j]
        front(t, slot)
        frame(t, slot, 50, 50, .77, .78, 1.35, "InOutCubic")
    move(199, 7, 48, 18, 5)
    move(204, 7, 52, 18, 4)
    move(208, 7, 50, 50, 5)
    photo(204, 27, 65)
    leave(215.5, 3, 4, 5, 6)
    for slot in (1, 2):
        size(215, slot, .46, .86, .9, "InCubic")


def bridge():
    # Hold perfectly still through the dropout, separate the two faces, then
    # let a single frame breathe through the long sustained "you".
    shade(248, INK, 77, 2)
    leave(248, 2)
    size(248, 1, 1.18, .94, 4)
    move(248, 7, 50, 50, 2)
    size(248, 7, 1.51, 1.51, 4)
    shade(254, PLUM, 86, 9)
    fx(254, 305, "Rain", 34, 6)
    enter(256, 2, 50, 50, 1.18, .94, d=0)
    for slot, x in [(1, 28), (2, 72)]:
        frame(256, slot, x, 50, .96, 1.28, 8)
        frame(272, slot, 50, 50, 1.43, 1.16, 8)
    photo(264, 72, 50)
    move(263, 7, 46, 50, 5)
    move(268, 7, 54, 50, 7)
    move(275, 7, 50, 50, 5)
    leave(280, 2)
    shade(280, BLUE, 82, 16)
    size(280, 1, 1.12, .98, 7)
    size(287, 1, 1.69, 1.39, 10)
    size(287, 7, 1.8, 1.8, 10)
    hit(296, ICE, 15, 6)
    size(297, 1, 1.41, .96, 7)
    size(297, 7, 1.62, 1.62, 7)
    shade(304, INK, 85, 8)
    size(304, 1, 1.57, .83, 8)


def refrains():
    # First take: the frame leads. Second take: two opposing wings carry the
    # same melody, with a gap in the centre for the words.
    shade(312, BLUE, 81, 8)
    size(312, 7, 1.76, 1.76, 15)
    size(312, 1, 1.5, 1.18, 8)
    move(312, 1, 45, 49, 8)
    move(312, 7, 45, 49, 8)
    move(320, 1, 55, 54, 7)
    move(329, 1, 50, 50, 6)
    move(320, 7, 53, 48, 5)
    move(329, 7, 50, 50, 4)
    size(328, 1, 1.56, .76, 8)
    size(336, 1, 1.34, 1.2, 4)
    shade(336, PLUM, 86, 6)
    enter(340, 2, 50, 50, 1.34, 1.2, d=0)
    for slot, sign in [(1, -1), (2, 1)]:
        frame(340, slot, 50+sign*21, 50, .96, 1.36, 6)
        arc(346, slot, [(0, 50+sign*21, 50), (6, 50, 45+sign*25),
                        (11, 50-sign*21, 50), (18, 50, 50)])
        size(346, slot, .88, .53, 6)
        size(352, slot, .94, 1.24, 5)
        size(357, slot, 1.52, 1.05, 7)
    front(352, 2)
    photo(356, 29, 50)
    front(364, 1)
    for slot, y in [(1, 69), (2, 18)]:
        frame(364, slot, 50, y, 1.52, .43, 5)
    hit(376, RED, 31, 2)
    shade(376, WINE, 89, 2)
    front(376, 2)
    frame(376, 1, 23, 45, .71, 1.28, 1.45, "OutCubic")
    frame(376.5, 2, 68, 52, 1.04, 1.25, 1.78, "OutCubic")
    for slot, b, x, y in [(3, 377, 50, 71), (4, 379, 50, 21),
                          (5, 381, 71, 48), (6, 382, 29, 48)]:
        enter(b, slot, 50, 48, .67, .62, d=.56)
        frame(b+.56, slot, x, y, 1.33 if slot < 5 else .58,
              .44 if slot < 5 else 1.48, 1.25, "OutCubic")
    frame(380, 1, 40, 66, 1.14, .6, 1.45, "OutCubic")
    frame(382, 2, 57, 29, 1.2, .69, 1.55, "OutCubic")
    for j, slot in enumerate((5, 3, 1, 4, 6, 2)):
        t = 384+j*.5
        frame(t, slot, 50, 49, 1.47, 1.22, 1.42, "InCubic")
        front(t, slot)
    leave(388, 3, 4, 5, 6)
    frame(392, 1, 24, 50, .78, 1.35, 1.42, "OutQuart")
    frame(393, 2, 74, 50, .81, 1.2, 1.35, "OutQuart")
    frame(394.5, 1, 49, 68, 1.48, .52, 1.53, "OutCubic")
    frame(396, 2, 52, 27, 1.32, .58, 1.4, "OutCubic")
    photo(384, 75, 50)
    # Bass drops out for four beats before each of these returns.
    for cut in (388, 420):
        shade(cut, INK, 76, .75)
        hit(cut+4, RED, 22)
        size(cut+4, 7, 1.85, 1.85, .55, "OutCubic")
        size(cut+4.55, 7, 1.76, 1.76, 2)
    shade(392, PLUM, 85, 6)
    frame(398, 1, 68, 55, .83, 1.25, 1.27, "OutCubic")
    frame(399.5, 2, 32, 49, .93, 1.13, 1.4, "OutCubic")
    frame(401, 1, 50, 19, 1.63, .48, 1.85, "OutCubic")
    frame(402.5, 2, 50, 70, 1.63, .48, 1.5, "OutCubic")
    hit(403, RED, 16)
    for slot, sign in [(1, -1), (2, 1)]:
        arc(405, slot, [(0, 50, 44.5+25.5*sign), (6, 50-sign*22, 50),
                        (12, 50, 44.5-25.5*sign), (18, 50+22*sign, 50)])
        size(405, slot, .91, 1.29, 6)
        size(411, slot, 1.43, .48, 6)
        size(417, slot, .91, 1.29, 6)
        frame(424+slot-1, slot, 50, 50, 1.5, 1.27, 1.65, "OutCubic")
        frame(427+slot-1, slot, 50+sign*21, 49, .86, 1.32, 1.65)
        frame(430.5+slot-1, slot, 50, 48+sign*21, 1.46, .55, 1.6)
        frame(434+slot-1, slot, 50, 50, .76, .69, 1, "InCubic")
    front(411, 1)
    front(417, 2)
    shade(416, WINE, 88, 7)
    shade(424, WINE, 88, .75)
    size(428, 7, 1.56, 1.56, 9)


def finale():
    # The vocal lands on a wide frame. The two halves part on the snare
    # and the last three windows pull away from the first three.
    hit(440, ICE, 37, 1.4)
    shade(440, BLUE, 89, .6)
    front(440, 2, 1)
    impact(440, 2, (1.68, 1.35), (.7, .62), .5, 1.5)
    size(440, 1, .7, .62, 1.6)
    # Distinct attacks and trajectories. The top and bottom runners cut
    # through the twins while the middle pane plays the syncopated kick.
    lanes = [
        (442, [(444, 26, 49), (447, 41, 23), (450, 76, 49), (453, 55, 72)]),
        (442.5, [(445, 74, 60), (448, 50, 38), (451, 23, 66), (453.5, 31, 25)]),
        (443, [(445.5, 45, 71), (449, 76, 66), (451, 53, 40), (453, 22, 44)]),
        (444, [(446, 34, 28), (449, 65, 24), (451.5, 46, 66), (454, 77, 56)]),
        (445, [(447, 74, 47), (449, 58, 70), (452, 33, 49), (454, 66, 25)]),
        (446.5, [(448, 27, 48), (450.5, 55, 29), (453, 75, 51)]),
    ]
    for i, (t, points) in enumerate(lanes):
        slot = i+1
        if i >= 2:
            enter(t, slot, 50, 50, .63, .56, d=.6)
        x = 50+(i-2.5)*11
        arc(0, slot, [(t, 50, 50), *points, (456, x, 49)])
        # Change from a horizontal bank to a crossing diagonal on the bass break.
        frame(456, slot, x, 48, .37, 1.54, 1.25, "OutQuart")
        frame(458+i*.25, slot, 100-x, 22+10*i, .64, .59, 4.5, "InOutCubic")
        frame(464, slot, x, 72-10*i, .68, .62, 4, "InOutCubic")
        frame(468, slot, 50, 49, 1.49, .21, 2, "InCubic")
    for t, slot in [(443, 1), (445, 2), (447, 6), (448, 4), (449, 2), (450.5, 3),
                    (452, 1), (453, 5), (454.5, 6)]:
        front(t, slot)
    impact(445, 2, (.51, 1.04), (.7, .62), .28, .86)
    impact(448, 4, (1.12, .32), (.63, .56), .29, 1.3)
    impact(452, 1, (1.1, .45), (.7, .62), .32, 1.38)
    hit(447, RED, 18, 1.25)
    photo(449, 23, 42)
    front(456, 3, 4)
    shade(456, PLUM, 84, .5)
    hit(456, LILAC, 25)
    front(461, 1, 6)
    front(466, 5, 2)
    hit(464, RED, 20)
    shade(464, WINE, 89, 1.5)
    leave(470, 3, 4, 5, 6)
    # A two-beat suspension before the drum fill. The wings spring from
    # the centre, followed by the corners, and trade sides in pairs.
    size(470, 1, .39, .21, 1, "OutExpo")
    size(470, 2, .39, .21, 1, "OutExpo")
    hit(472, RED, 38, 1.5)
    fx(472, 472.75, "RadialBlur", 55, .2)
    front(472, 1, 2)
    for i in range(6):
        slot, side = i+1, 1 if i % 2 else -1
        t = 472+(i//2)*1.5
        if i >= 2:
            enter(t, slot, 50, 49, .39, .21, d=0)
        x = 50+side*(26 if i < 2 else 13)
        y = [49, 49, 71, 25, 25, 71][i]
        frame(t, slot, x, y, .71, 1.41 if i < 2 else .7, 1.75, "OutCubic")
        # Interleave wide and narrow rows, then reverse the stagger.
        row = i//2
        frame(477, slot, 50+side*(25-7*row), 23+24*row, .75+.13*row, .52, 2)
        frame(480+i*.25, slot, 50-side*(11+7*row), 23+24*row, 1.01-.13*row, .52, 3)
        frame(485, slot, 50, 50, .74, .67, 3, "InOutCubic")
    front(479, 6, 3, 4, 5)
    shade(480, INK, 79, .6)
    photo(481, 24, 72)
    hit(488, ICE, 35)
    shade(488, BLUE, 89, .5)
    front(488, 1)
    # Last kick: split into a six-point ring and dive back towards the lyric.
    for i in range(6):
        angle = i * math.pi / 3
        ring = [(0, 50, 50)]
        for j in range(9):
            a = angle + (1 if i % 2 else -1)*j*math.pi/8
            ring.append((1.75+j*.75, 50+27*math.cos(a), 49+24*math.sin(a)))
        ring.append((10, 50, 50))
        arc(488, i+1, ring)
    for t, slot in [(489, 3), (490.5, 5), (492, 4), (493, 1), (494.5, 6), (496, 2)]:
        front(t, slot)
    hit(496, RED, 22)
    shade(496, INK, 84, 5)
    leave(498, 3, 4, 5, 6)
    front(498, 2)
    size(498, 2, 1.5, 1.24, 1.5, "OutCubic")
    leave(500.5, 2, d=2)
    front(500.5, 1)
    size(500, 1, 1.56, 1.16, 1.2, "OutCubic")
    size(500, 7, 1.8, 1.8, 3.75)
    leave(504.5, 1, d=.75)
    shade(504.5, INK, 0, 2.5)


# Snapshots of the percussion in song.ogg. Each digit is the relative
# energy of a 1/16-beat slice (~20 ms), combining bass, mids and transients.
# Kept in the score so rebuilding doesn't require NumPy or a decoder.
BREAKS = [
    # beat, length, waveform, last audible word to leave on the backdrop
    (39.5, 0.65, "487868744789998654331000", "time"),
    (54.5, 0.84, "653333315898987654433320", "time"),
    (78.75, 0.62, "553054433211344320007999", ""),
    (86.75, 1.08, "331044443442557958758877", "do"),
    (90.5, 0.66, "756554205556962146656766", ""),
    (95.35, 0.61, "431265352006569764677434", ""),
    (101.5, 0.56, "635213005524245596442322", "know"),
    (107, 0.7, "453596205664576547655245", ""),
    (110.5, 1.25, "953211014564953234433410", ""),
    (118.5, 1.26, "976544343333332033332000", "do"),
    (132, 0.85, "578888764300578999775310", ""),
    (148, 1.5, "698889862110388768862001", ""),
    (163, 1.1, "785899416212100045755543", "look"),
    (177, 0.8, "784887427222000079698852", ""),
    (185.5, 1.18, "476966433211000044344110", "phone"),
    (196.5, 1.15, "578966546433320057778863", ""),
    (201.5, 0.74, "488987654321221232222210", ""),
    (205.5, 0.82, "699897656511331044433443", ""),
    (209.5, 0.86, "599697734310221233312211", ""),
    (214.5, 1.35, "133333305998876059887650", "do"),
    (218.5, 0.6, "947553204537963156755755", ""),
    (223.35, 0.62, "310253251015569763676224", ""),
    (229, 0.63, "269077669675221179482578", "you"),
    (236, 0.87, "699786786284732086666545", ""),
    (242.5, 1.05, "546532234547962056754654", "you"),
    (373.75, 1.5, "668664445520565555326897", ""),
    (387.5, 1.25, "548962228765433221001121", "something"),
    (404, 0.98, "301114458963554867788788", "hurt"),
    (420.5, 0.84, "798820046565466776676375", "worse"),
    (437, 2.22, "777676985984657602343756", "her"),
    (442.5, 1.1, "943342303424432435335443", "won't"),
    (446.5, 0.87, "962123347552542445026330", ""),
    (453.5, 1.52, "734164138402476496425545", ""),
    (459.5, 0.79, "556156303967955853657401", ""),
    (466.5, 1.25, "943230003300210145424541", ""),
    (470.25, 1.3, "773395334211111000000011", ""),
    (475.5, 0.68, "100000216969687385598776", ""),
    (478.5, 0.79, "963311104334842431644542", ""),
    (483, 0.96, "466642343223200068899875", ""),
    (486.75, 1.19, "334359786745642140118750", ""),
    (490.5, 0.83, "543044549755342244232544", ""),
    (495.5, 1.08, "436688868630574496584555", ""),
    (499, 0.53, "975576344271254256306636", "you"),
]


def percussion():
    # The kick changes the wash. Leave at least two beats between full-screen
    # pulses. Faster notes use the individual panes and the torn waveform.
    accents = [
        (28, 19), (32, 29), (36, 18), (44, 21), (48, 33), (52, 17), (60, 30),
        (64, 23), (68, 30), (72, 19), (76, 27), (80, 33), (83, 20),
        (91, 27), (94, 21), (99, 32), (102, 19), (107, 30), (110, 22),
        (115, 26), (120, 22), (124, 16), (132, 24), (136, 22), (140, 17),
        (144, 26), (154, 21), (156, 29), (160, 26), (164, 32), (168, 25),
        (172, 29), (180, 26), (184, 23), (187, 32), (192, 23), (195, 25),
        (199, 30), (201.5, 19), (204, 31), (207, 24), (209.5, 29), (212, 34),
        (219, 28), (222, 24), (227, 30), (230, 21), (235, 32), (238, 26),
        (243, 27), (336, 22), (340, 15), (344, 21), (348, 18), (352, 24),
        (356, 21), (360, 31), (364, 23), (368, 34), (372, 20), (380, 22),
        (384, 32), (387, 21), (395, 22), (398, 27), (400, 19), (406, 25),
        (408, 32), (411, 23), (414.5, 26), (417, 30), (427, 26), (430, 26),
        (432, 31), (435, 22), (443, 29), (450, 24), (452, 32), (454, 21),
        (458, 25), (460, 29), (462, 22), (466, 27), (468, 32), (475, 24),
        (477.5, 28), (480, 20), (482, 30), (484, 28), (486, 20), (491, 29),
        (493, 24), (500, 21), (503.83, 33),
    ]
    for b, power in accents:
        hit(b, RED, power, .94 if power > 25 else .66)

    # The distortion needs detail to pull apart. Draw the spectrum and
    # afterimages ONLY in room 3. The live vocal always stays above them.
    def layer(uid, a, b, text, x, y, scale, tint, fade=0):
        cue(a, "FloatingText", rooms=[3], id=uid, text=text, textPosition=[x, y],
            font="Flash", color=tint, outlineColor="00000000", size=scale,
            mode="FadeOut" if fade else "HideAbruptly", fadeOutDuration=fade)
        cue(b-fade, "AdvanceText", id=uid)

    for i, (a, length, spectrum, word) in enumerate(BREAKS):
        b = a+length
        base = 10000+i*32
        # The individual columns read from left to right on the attack.
        y = (25 if i % 2 else 73) if word else (51, 30, 67)[i % 3]
        for j, value in enumerate(spectrum):
            offset = 0 if word else (j-11.5) * (0, 1.24, -.85)[i % 3]
            layer(base+j, a+.012*j, b, "|", 4+4*j, round(y+offset, 2), 9+int(value)*7,
                  "FF213FBB" if int(value) > 4 else "FF7B8977")
        if word:
            side = 1 if i % 2 else -1
            point = min(101, 850//len(word))
            for k, tint in enumerate(["31EBFF55", "FF002A88"]):
                layer(base+24+k, a+.06*k, b, word.upper(), 50+side*(5-k*9),
                      100-y+3*k, point, tint, .17)
        fx(a, b, "Aberration", 155 if word else 110, .06)
        fx(a, a+length*.74, "GlitchObstruction", 100, .055)
        if length >= 1:
            fx(a+.15, b, "VHSRewind", 65, .09)
            fx(a, a+.34, "Mosaic", 84, .12)
        elif i % 2:
            fx(a+.09, b, "WavyRows", 75, .1)
        else:
            fx(a, b, "ScreenWaves", 98, .08)


def sing_motion():
    # Window 7 follows the vocalist, including the off-grid consonants. The
    # frame carrying the native caption is free to follow the drums instead.
    for onset in [31.83, 47.83, 59.83, 67.83, 79.83, 87.83, 119.83,
                  152, 159, 168, 176, 184, 192, 215.83]:
        impact(onset, 7, (1.83, 1.83), (1.62, 1.62), .24, 1.08)
    for b in (256, 264, 272, 280):
        # The backing sample enters just below the held lead line.
        impact(b+6, 7, (1.66, 1.66), (1.51, 1.51), .37, .62)
    for b in (328.88, 339.06, 346.5, 354.48, 363, 371.88, 379, 389.32,
              395.88, 403.06, 410.5, 418.48, 427):
        impact(b, 7, (1.84, 1.84), (1.76, 1.76), .23, .7)
    for b, x, y, duration in [
        (26, 44, 54, 3), (31, 51, 49, 1.5), (35, 50, 50, 3),
        (75, 55, 51, 1.7), (78.8, 50, 50, 1.15),
        (112, 44, 47, 2), (116.5, 50, 50, 1.6),
        (136, 55, 48, 3), (143, 48, 52, 2), (148, 50, 50, 2),
        (160, 45, 52, 2), (166, 53, 48, 2), (169, 50, 50, 2),
        (223, 49, 53, 4), (230, 53, 47, 2), (237, 50, 50, 5),
        (341, 55, 51, 4), (346.5, 47, 48, 3), (355, 50, 50, 4),
        (379, 46, 52, 3), (387.5, 53, 48, 2), (393, 50, 50, 3),
        (408, 53, 52, 3), (414, 47, 49, 4), (421, 50, 50, 3),
        (438, 50, 56, 1.5), (440, 50, 50, 2),
    ]:
        move(b, 7, x, y, duration, "OutCubic")


def write_chart():
    events.sort(key=lambda e: (e["bar"], e["beat"]))
    tags = {e["tag"] for e in events if "tag" in e}
    for e in events:
        if e["type"] == "TagAction":
            assert e["Tag"] in tags
        if e["type"] == "SetWindowContent":
            assert (e["roomIndex"] == 3) == (e["y"] == 0)
        if e.get("y") == 0:
            assert e["type"] == "SetWindowContent"
        if "rooms" in e:
            live_word = e["type"] == "FloatingText" and e["id"] < 10000
            assert e["rooms"] == ([0] if live_word else [3])
        beat = (e["bar"]-1) * BARSIZE + e["beat"]-1
        end = beat + e.get("duration", e.get("easingDuration", 0))
        assert 0 <= beat and OFFSET_MS/1000 + end*60/BPM < END, e

    chart = dict(title="ALL THE TIME", beatsPerBar=BARSIZE, offsetMs=OFFSET_MS,
                 primaryBackdrop=True, smoothMoves=True, events=events)
    raw = json.dumps(chart, ensure_ascii=False, separators=(",", ":"))
    CHART.write_text(raw.replace('},{"bar"', '},\n{"bar"') + "\n", encoding="utf-8", newline="\n")
    print(f"{len(events)} events, {text_id} text cues, {word_count} vocal onsets")


if __name__ == "__main__":
    opening()
    breaks()
    verse()
    bridge()
    refrains()
    finale()
    vocals()
    sing_motion()
    percussion()
    write_chart()
