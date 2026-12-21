"""Clean, restrained animation-meme choreography for maps/weird-circle.

Direction inspired directly by maps/nimbasa-core/chart.json:
- Zero dot-spam, zero kaomojis, zero invented filler words.
- Only real song title ("Weird Circle") and audible lyrics ("yeah", "Darling", "circle", "angel").
- Windows 1-7 carry the visual animation via graduated sizes, smooth phase-continuous paths,
  diagonal staircase cascades, foreground swaps, and letter-by-letter RenameWindow reveals.
- Room 3 owns all fullscreen tinting, subtle camera moves, and vocal-chop glitch fills.
"""

import json
import math
from math import sin, cos, tau
from pathlib import Path

CHART_PATH = Path(__file__).with_name("chart.json")
BPM = 185.0
BEAT_S = 60.0 / BPM
BEATS_PER_BAR = 4
OFFSET_MS = 30
OFFSET_S = OFFSET_MS / 1000.0
SONG_DUR = 131.776

# Restrained, high-contrast desktop-cinema palette
INK = "080611"
MIDNIGHT = "0E0B1D"
PLUM = "18102D"
SLATE = "110F1E"
CRIMSON_BG = "220714"
TEAL_BG = "071822"
VELVET_BG = "1C0818"
ROYAL_BG = "10102A"
ROSE_BG = "210A1C"

BONE = "FFF3DC"
RED = "FF345A"
ICE = "88ECE4"
VIOLET = "9E92EC"
MUTED = "7D74A4"

orig_doc = json.loads(CHART_PATH.read_text(encoding="utf-8"))
PLAY_SONG = next(e for e in orig_doc["events"] if e["type"] == "PlaySong")

EVENTS = [
    PLAY_SONG,
    {"bar": 1, "beat": 1, "type": "SetWindowContent", "y": 0, "contentMode": "Room", "roomIndex": 3},
]
_uid = 0
_bg_color = "000000"
_bg_op = 0


def t_to_bb(t: float, is_tag: bool = False):
    base = 0.0 if is_tag else OFFSET_S
    beats = round((t - base) / BEAT_S, 6)
    assert beats >= 0 and t < SONG_DUR, f"Time out of range: {t}s (beats={beats})"
    return int(beats // BEATS_PER_BAR) + 1, round(beats % BEATS_PER_BAR + 1.0, 6)


def ev(t: float, etype: str, **fields):
    bar, beat = t_to_bb(t, is_tag=("tag" in fields))
    EVENTS.append({"bar": bar, "beat": beat, "type": etype, **fields})


def pos(x: float, y: float):
    return [round(x, 3), round(y, 3)]


def fx(a: float, b: float, preset: str, intensity: float = 100, dur_s: float = 0.0, ease: str = "InOutSine"):
    d = round(dur_s / BEAT_S, 4)
    ev(a, "SetVFXPreset", rooms=[3], preset=preset, intensity=intensity, enable=True, duration=d, ease=ease)
    ev(b, "SetVFXPreset", rooms=[3], preset=preset, intensity=intensity, enable=False, duration=d, ease=ease)


def invert(t: float, enable: bool):
    ev(t, "InvertColors", rooms=[3], enable=enable)


def bg(t: float, color: str, opacity: float, dur_s: float = 0.8, ease: str = "InOutSine"):
    global _bg_color, _bg_op
    ev(
        t,
        "CustomFlash",
        rooms=[3],
        background=True,
        startColor=_bg_color,
        endColor=color,
        startOpacity=_bg_op,
        endOpacity=opacity,
        duration=round(dur_s / BEAT_S, 4),
        ease=ease,
    )
    _bg_color, _bg_op = color, opacity


def flash(t: float, color: str, start_op: float = 28, dur_s: float = 0.28):
    ev(
        t,
        "CustomFlash",
        rooms=[3],
        background=False,
        startColor=color,
        endColor=color,
        startOpacity=start_op,
        endOpacity=0,
        duration=round(dur_s / BEAT_S, 4),
        ease="OutQuad",
    )


def cam(t: float, x: float = 50, y: float = 50, zoom: float = 100, angle: float = 0, dur_s: float = 1.0, ease: str = "InOutSine"):
    ev(
        t,
        "MoveCamera",
        rooms=[3],
        cameraPosition=pos(x, y),
        zoom=round(zoom, 3),
        angle=round(angle, 3),
        duration=round(dur_s / BEAT_S, 4),
        ease=ease,
    )


def text_r3(
    a: float,
    b: float,
    s: str,
    x: float = 50,
    y: float = 50,
    size: float = 44,
    color: str = BONE,
    fade_s: float = 0.25,
    font: str = "Flash",
    outline: str = INK,
):
    global _uid
    _uid += 1
    uid = _uid
    ev(
        a,
        "FloatingText",
        id=uid,
        rooms=[3],
        text=s,
        textPosition=pos(x, y),
        size=size,
        anchor="MiddleCenter",
        color=color,
        outlineColor=outline,
        font=font,
        mode="FadeOut" if fade_s > 0 else "HideAbruptly",
        fadeOutDuration=round(fade_s / BEAT_S, 4),
    )
    ev(b, "AdvanceText", id=uid)
    return uid


def move(t: float, y: int, x: float, py: float, dur_s: float = 0.0, ease: str = "InOutSine", **kw):
    ev(
        t,
        "NewWindowDance",
        y=y,
        preset="Move",
        position=pos(x, py),
        easingDuration=round(dur_s / BEAT_S, 4),
        ease=ease,
        **kw,
    )


def resize(t: float, y: int, sx: float, sy: float, dur_s: float = 0.0, ease: str = "OutQuart"):
    ev(
        t,
        "WindowResize",
        y=y,
        scale=[round(sx, 3), round(sy, 3)],
        zoomMode="Fit",
        duration=round(dur_s / BEAT_S, 4),
        ease=ease,
    )


def name(t: float, y: int, s: str):
    ev(t, "RenameWindow", y=y, action="Set", text=s)


def type_title(t0: float, y: int, full_text: str, step_s: float = 0.14):
    cur = ""
    for i, ch in enumerate(full_text):
        cur += ch
        if ch != " ":
            name(t0 + i * step_s, y, cur)


def show_win(t: float, y: int, x: float, py: float, title: str, sx: float = 0.56, sy: float = 0.15, pop_s: float = 0.0):
    ev(t, "SetWindowContent", y=y, contentMode="Room", roomIndex=1)
    name(t, y, title)
    move(t, y, x, py, 0)
    if pop_s > 0:
        resize(t, y, 0.04, 0.04, 0)
        ev(t, "HideWindow", y=y, show=True, transparent=True, frameless=False)
        resize(t + 0.01, y, sx, sy, pop_s, "OutQuart")
    else:
        resize(t, y, sx, sy, 0)
        ev(t, "HideWindow", y=y, show=True, transparent=True, frameless=False)


def hide_win(t: float, y: int):
    ev(t, "HideWindow", y=y, show=False)


def order(t: float, ord_list):
    ev(t, "ReorderWindows", order=ord_list)


def path(y: int, a: float, b: float, fn, step_s: float = 0.08):
    n = max(2, math.ceil((b - a) / step_s))
    dt = (b - a) / n
    for j in range(n):
        u = (j + 1) / n
        move(a + j * dt, y, *fn(u), dt, "Linear")


def graduated_train(a: float, b: float, count: int, fn, lag: float, titles=None, base_w: float = 0.56, w_step: float = 0.055):
    for i in range(1, count + 1):
        start = a + (i - 1) * lag
        end = b - (count - i) * lag
        w = max(0.28, base_w - (i - 1) * w_step)
        h = 0.16 if i == 1 else max(0.115, 0.15 - (i - 1) * 0.008)
        ttl = titles[i - 1] if titles and i - 1 < len(titles) else "circle"
        if i == 1:
            resize(start, i, w, h, 0.25, "OutCubic")
            name(start, i, ttl)
        else:
            show_win(start, i, *fn(0.0), ttl, sx=w, sy=h, pop_s=0.18)
        path(i, start, end, fn)
        if i != 1:
            hide_win(end, i)
    order(a, list(range(1, 8)) + [0])


def echo_pop_r3(t: float, end: float, s: str, color_hex: str, size: float = 96, fade_s: float = 0.6):
    """Subtle oversized translucent watermark behind native windows (nimbasa-core signature)."""
    text_r3(t, end, s, 50, 50, size=size, color=color_hex, fade_s=fade_s, font="Flash", outline="00000000")


def lyric(a: float, b: float, syll: str, split_times: list, col_main: str = BONE, col_accent: str = RED, size: float = 68, y: float = 50):
    parts = syll.split("/")
    assert len(split_times) == len(parts) - 1
    if len(parts) == 2:
        rich = f"<color=#{col_main}>{parts[0]}</color>/<color=#{col_accent}>{parts[1]}</color>"
    else:
        rich = syll
    uid = text_r3(a, b, rich, 50, y, size=size, color=col_main, fade_s=0.18, font="Flash", outline=INK)
    for j, t in enumerate([a] + split_times):
        if j > 0:
            ev(t, "AdvanceText", id=uid)
        name(t, 1, "".join(parts[: j + 1]))
    name(b + 0.02, 1, "Weird Circle")


def cascade_chop(a: float, b: float, pt, delta, accent: str, invert_mid: bool = True):
    """Clean diagonal staircase of shrinking native windows + chop glitch + `win` snap-back."""
    fx(a, b, "Aberration", 115, 0.05)
    fx(a, b, "HallOfMirrors", 95, 0.04)
    fx(a + 0.08, b, "GlitchObstruction", 90, 0.04)
    if invert_mid:
        mid = (a + b) * 0.5
        invert(mid, True)
        invert(min(b - 0.04, mid + 0.14), False)
    flash(a, accent, 26, 0.22)

    for i in range(2, 8):
        t = a + (i - 2) * BEAT_S * 0.5
        if t < b - 0.16:
            w = max(0.28, 0.54 - (i - 2) * 0.042)
            h = 0.145
            show_win(t, i, pt[0] + delta[0] * (i - 1), pt[1] + delta[1] * (i - 1), "Weird Circle" if i == 2 else "circle", sx=w, sy=h, pop_s=0.12)
            order(t, [i] + [j for j in range(8) if j != i])
    ev(b - 0.36, "TagAction", Tag="win", Action="Run")
    for i in range(2, 8):
        hide_win(b, i)


# ---------------------------------------------------------------------------
# Init windows 1-7 on empty room 1 (native title bars only)
# ---------------------------------------------------------------------------
for i in range(1, 8):
    ev(0.03, "SetWindowContent", y=i, contentMode="Room", roomIndex=1)
    resize(0.03, i, 0.56 if i == 1 else 0.42, 0.15, 0)
    hide_win(0.03, i)

# Reusable `win` tag: pull echoes smoothly to center
for i in range(2, 8):
    move(0.0, i, 50, 50, 0.95, "InOutCubic", tag="win")

# Leave the vocal chops and center captions clear. Each photo fades before the cut.
for side, x in (("left", 19), ("right", 81)):
    ev(0.0, "RandomImage", tag="photo_" + side, rooms=[3], position=[x, 50],
       source="pictures", scale=0.30, duration=7, fadeOutDuration=1.5)
for t, side in [(7.80, "left"), (18.66, "right"), (32.46, "left"),
                (42.18, "right"), (61.76, "left"), (69.07, "right"),
                (80.04, "right"), (95.60, "left")]:
    ev(t, "TagAction", Tag="photo_" + side, Action="Run")

# Subtle continuous film grade
fx(0.04, 125.5, "Grain", 12, 1.5)
fx(2.0, 124.5, "Vignette", 82, 2.0)

# ===========================================================================
# ACT 1 — QUIET OPENING (0.03s -> 12.46s, Bars 1-10)
# ===========================================================================
bg(0.03, MIDNIGHT, 68, 3.6)
cam(0.03, 50, 50, 100, 0, 0)

# Minimal spaced title card (nimbasa-core intro aesthetic)
text_r3(1.6, 5.8, "W   E   I   R   D", 50, 56, size=34, color=BONE, fade_s=0.9, font="Flash", outline=INK)
text_r3(2.8, 5.8, "C   I   R   C   L   E", 50, 44, size=34, color=ICE, fade_s=0.9, font="Flash", outline=INK)

# Lead window pops in cleanly and types out its own title
show_win(3.92, 1, 50, 26, "W", sx=0.58, sy=0.16, pop_s=0.45)
type_title(4.05, 1, "Weird Circle", step_s=0.18)
move(4.2, 1, 50, 32, 8.2, "InOutSine")

# ===========================================================================
# ACT 2 — SOFT MELODY RISE (12.46s -> 24.68s, Bars 10-19)
# ===========================================================================
bg(12.46, PLUM, 76, 2.4)
cam(12.46, 50, 50, 105, 0, 6.0, "InOutSine")
move(12.46, 1, 26, 66, 5.8, "InOutSine")

# Mirror companion window answers quietly from opposite corner
show_win(14.3, 2, 74, 34, "circle", sx=0.46, sy=0.14, pop_s=0.38)
move(14.3, 2, 70, 38, 4.0, "InOutSine")
order(14.3, [1, 2, 3, 4, 5, 6, 7, 0])

cam(18.66, 50, 50, 101, 0, 5.8, "InOutSine")
move(18.66, 1, 50, 74, 5.8, "InOutSine")
move(18.66, 2, 50, 26, 5.8, "InOutSine")
order(18.66, [2, 1, 3, 4, 5, 6, 7, 0])
hide_win(24.5, 2)

# ===========================================================================
# ACT 3 — GRADUATED ORBIT BUILD (24.68s -> 36.35s, Bars 20-28)
# ===========================================================================
bg(24.68, "171030", 80, 1.4)
fx(24.68, 36.04, "ScreenWaves", 16, 0.6)
cam(24.68, 50, 50, 106, 0, 5.2, "InOutSine")
cam(30.2, 50, 50, 101, 0, 5.6, "InOutSine")

graduated_train(
    24.68, 36.04, 4,
    lambda u: (50 + 30 * sin(tau * u), 50 + 27 * cos(tau * u)),
    0.34,
    titles=["Weird Circle", "Weird Circle", "Circle", "circle"],
    base_w=0.56,
    w_step=0.06,
)

# ===========================================================================
# ACT 4 — "yeah" & STILLNESS BEFORE DROP 1 (36.35s -> 46.52s)
# ===========================================================================
bg(36.35, SLATE, 78, 1.0)
move(36.35, 1, 50, 24, 1.6, "InOutSine")
resize(36.35, 1, 0.56, 0.15, 0.4, "OutCubic")

# "yeah" vocal punch (39.56s) with oversized translucent echo
flash(39.56, BONE, 22, 0.3)
cam(39.56, 50, 50, 109, 0, 0.25, "OutCubic")
echo_pop_r3(39.56, 40.35, "yeah", "FFF3DC38", size=102, fade_s=0.55)
lyric(39.56, 40.15, "yeah", [], BONE, RED, size=62, y=50)
cam(40.35, 50, 50, 100, 0, 2.2, "InOutSine")

# Breath / stillness
bg(41.54, SLATE, 72, 1.4)
move(41.54, 1, 50, 50, 4.4, "InOutSine")
name(41.54, 1, "Weird Circle")

# Pre-drop diagonal staircase chop (46.52 -> 47.38)
cascade_chop(46.52, 47.38, (22, 74), (8, -6), RED, invert_mid=True)

# ===========================================================================
# ACT 5 — DROP 1: SPLIT CHOREOGRAPHY & CHOP CASCADES (47.38s -> 57.76s)
# ===========================================================================
bg(47.38, CRIMSON_BG, 86, 0.22)
flash(47.38, RED, 34, 0.3)
fx(47.38, 47.72, "RadialBlur", 32, 0.12)
cam(47.38, 50, 50, 107, -1.8, 0.3, "OutCubic")
echo_pop_r3(47.38, 49.4, "CIRCLE", "FF345A3E", size=102, fade_s=0.9)

# Clean opposing-diagonal window pair trading foreground
move(47.38, 1, 22, 74, 0.35, "OutCubic")
name(47.38, 1, "Weird")
show_win(47.38, 2, 78, 26, "Circle", sx=0.52, sy=0.15, pop_s=0.22)
order(47.38, [1, 2, 3, 4, 5, 6, 7, 0])

move(48.68, 1, 78, 72, 2.4, "InOutSine")
move(48.68, 2, 22, 28, 2.4, "InOutSine")
cam(48.68, 50, 50, 102, 1.5, 2.3, "InOutSine")
order(49.97, [2, 1, 3, 4, 5, 6, 7, 0])

# Vocal chop 1 (51.27 -> 52.57)
move(51.27, 1, 50, 50, 0.85, "InOutCubic")
hide_win(51.27, 2)
cascade_chop(51.27, 52.57, (20, 76), (9, -6), ICE, invert_mid=True)

# Second half mirrors cleanly
bg(52.57, "1C0716", 86, 0.25)
flash(52.57, ICE, 30, 0.28)
cam(52.57, 50, 50, 107, 1.8, 0.3, "OutCubic")
echo_pop_r3(52.57, 54.6, "WEIRD", "88ECE43A", size=102, fade_s=0.9)

move(52.57, 1, 78, 74, 0.35, "OutCubic")
name(52.57, 1, "Circle")
show_win(52.57, 2, 22, 26, "Weird", sx=0.52, sy=0.15, pop_s=0.22)
move(53.87, 1, 22, 72, 2.4, "InOutSine")
move(53.87, 2, 78, 28, 2.4, "InOutSine")
cam(53.87, 50, 50, 102, -1.4, 2.3, "InOutSine")

# Vocal chop 2 (56.46 -> 57.76)
move(56.46, 1, 50, 50, 0.85, "InOutCubic")
hide_win(56.46, 2)
cascade_chop(56.46, 57.76, (80, 76), (-9, -6), RED, invert_mid=True)

# ===========================================================================
# ACT 6 — DROP 1B: FIGURE-8 RIBBON (57.76s -> 68.425s)
# ===========================================================================
bg(57.76, TEAL_BG, 86, 0.35)
flash(57.76, ICE, 28, 0.28)
fx(57.76, 58.12, "RadialBlur", 30, 0.12)
cam(57.76, 50, 50, 105, 0, 4.8, "InOutSine")
cam(63.09, 50, 50, 101, 0, 5.2, "InOutSine")
echo_pop_r3(57.76, 59.8, "CIRCLE", "88ECE432", size=102, fade_s=1.0)

graduated_train(
    57.76, 68.425, 5,
    lambda u: (50 - 31 * sin(tau * u), 50 + 24 * sin(2 * tau * u)),
    0.24,
    titles=["Weird Circle", "Weird Circle", "Circle", "Circle", "circle"],
    base_w=0.56,
    w_step=0.055,
)

# ===========================================================================
# ACT 7 — HALF-TIME ARC (68.425s -> 78.84s)
# ===========================================================================
bg(68.425, VELVET_BG, 85, 0.3)
flash(68.425, RED, 24, 0.26)
cam(68.425, 50, 50, 104, -1.2, 4.2, "InOutSine")
cam(73.61, 50, 50, 100, 1.2, 3.8, "InOutSine")

graduated_train(
    68.425, 77.5, 3,
    lambda u: (50 + 32 * sin(tau * u), 52 - 22 * cos(tau * u)),
    0.32,
    titles=["Weird Circle", "Circle", "circle"],
    base_w=0.58,
    w_step=0.07,
)

# Vertical tight stack chop (77.5 -> 78.8) -> drops to quiet break
cascade_chop(77.5, 78.8, (50, 22), (0, 8), ICE, invert_mid=True)

# ===========================================================================
# ACT 8 — QUIET BREAK (78.84s -> 84.35s)
# ===========================================================================
bg(78.84, INK, 72, 1.1)
cam(78.84, 50, 50, 98, 0, 3.2, "InOutSine")
name(78.84, 1, "Weird Circle")
resize(78.84, 1, 0.52, 0.14, 0.6, "InOutSine")
move(78.84, 1, 50, 34, 4.8, "InOutSine")

# ===========================================================================
# ACT 9 — BUILD 2 + "yeah" (84.35s -> 90.19s)
# ===========================================================================
bg(84.35, "1B0E2A", 82, 1.0)
fx(84.35, 89.8, "ScreenWaves", 16, 0.5)
move(84.35, 1, 50, 72, 3.4, "InOutSine")
cam(84.35, 50, 50, 104, 0, 3.2, "InOutSine")

flash(87.98, BONE, 26, 0.28)
cam(87.98, 50, 50, 110, 0, 0.22, "OutCubic")
echo_pop_r3(87.98, 88.8, "yeah", "FFF3DC3C", size=102, fade_s=0.55)
lyric(87.98, 88.58, "yeah", [], BONE, ICE, size=62, y=50)
cam(88.62, 50, 50, 102, 0, 1.4, "InOutSine")

# ===========================================================================
# ACT 10 — DROP 2: FULL 6-WINDOW CAROUSEL (90.19s -> 101.22s)
# ===========================================================================
bg(90.19, ROYAL_BG, 87, 0.25)
flash(90.19, RED, 36, 0.3)
fx(90.19, 90.55, "RadialBlur", 36, 0.12)
fx(90.19, 101.22, "VHS", 20, 0.25)
cam(90.19, 50, 50, 106, 0, 5.2, "InOutSine")
cam(95.6, 50, 50, 101, 0, 5.4, "InOutSine")
echo_pop_r3(90.19, 92.6, "CIRCLE", "FF345A38", size=102, fade_s=1.1)

graduated_train(
    90.19, 101.22, 6,
    lambda u: (50 - 33 * sin(tau * u), 50 + 27 * cos(tau * u)),
    0.26,
    titles=["Weird Circle", "Weird Circle", "Circle", "Circle", "circle", "circle"],
    base_w=0.56,
    w_step=0.048,
)

# ===========================================================================
# ACT 11 — FINAL CHORUS: "Darling, circle, Darling, angel" (101.22s -> 121.98s)
# ===========================================================================
# Phrase 1 (rose-wine + crimson accent)
bg(101.22, ROSE_BG, 86, 0.4)
flash(101.39, RED, 24, 0.3)
cam(101.22, 50, 50, 104, 0, 5.0, "InOutSine")

resize(101.22, 1, 0.56, 0.15, 0.3, "OutCubic")
move(101.22, 1, 26, 32, 4.6, "InOutSine")
show_win(101.22, 2, 74, 68, "Weird Circle", sx=0.50, sy=0.145, pop_s=0.35)
move(101.22, 2, 74, 32, 4.6, "InOutSine")
order(101.22, [1, 2, 3, 4, 5, 6, 7, 0])

echo_pop_r3(101.39, 102.8, "Darling", "FF345A28", size=98, fade_s=0.7)
lyric(101.39, 102.09, "Dar/ling", [101.71], BONE, RED, size=68, y=50)
lyric(103.27, 103.87, "cir/cle", [103.55], BONE, ICE, size=68, y=50)

cam(105.89, 50, 50, 107, 0, 5.2, "InOutSine")
move(105.89, 1, 50, 22, 5.2, "InOutSine")
move(105.89, 2, 50, 78, 5.2, "InOutSine")

lyric(106.57, 107.31, "Dar/ling", [106.90], BONE, RED, size=68, y=50)
echo_pop_r3(110.24, 111.7, "angel", "FFF3DC2C", size=98, fade_s=0.8)
lyric(110.24, 111.51, "an/gel", [110.63], BONE, ICE, size=72, y=50)

# Phrase 2 (deep teal + ice accent)
bg(111.77, TEAL_BG, 86, 0.4)
flash(111.77, ICE, 24, 0.3)
cam(111.77, 50, 50, 104, 0, 5.0, "InOutSine")

move(111.77, 1, 74, 30, 5.0, "InOutSine")
move(111.77, 2, 26, 70, 5.0, "InOutSine")
order(111.77, [2, 1, 3, 4, 5, 6, 7, 0])

echo_pop_r3(111.77, 113.1, "Darling", "88ECE42A", size=98, fade_s=0.7)
lyric(111.77, 112.47, "Dar/ling", [112.09], BONE, ICE, size=68, y=50)
lyric(113.65, 114.25, "cir/cle", [113.93], BONE, RED, size=68, y=50)

cam(116.96, 50, 50, 107, 0, 5.0, "InOutSine")
move(116.96, 1, 50, 78, 5.0, "InOutSine")
move(116.96, 2, 50, 22, 5.0, "InOutSine")
order(116.96, [1, 2, 3, 4, 5, 6, 7, 0])

lyric(116.95, 117.69, "Dar/ling", [117.28], BONE, ICE, size=68, y=50)
echo_pop_r3(120.62, 122.0, "angel", "88ECE430", size=98, fade_s=0.8)
lyric(120.62, 121.89, "an/gel", [121.01], BONE, RED, size=72, y=50)

# ===========================================================================
# ACT 12 — SOFT RELEASE / OUTRO (121.98s -> 131.0s)
# ===========================================================================
hide_win(122.15, 2)
bg(122.15, INK, 80, 1.4)
fx(122.15, 126.0, "ScreenWaves", 14, 0.9)
cam(122.15, 50, 50, 100, 0, 4.0, "InOutSine")

name(122.15, 1, "Weird Circle")
resize(122.15, 1, 0.54, 0.15, 1.0, "InOutSine")
move(122.15, 1, 50, 50, 6.4, "InOutSine")

bg(126.0, INK, 0, 4.8, "InOutSine")
hide_win(130.6, 1)

# ---------------------------------------------------------------------------
# Sort & audit invariants
# ---------------------------------------------------------------------------
EVENTS.sort(key=lambda e: (e["bar"], e["beat"]))
for e in EVENTS:
    if "rooms" in e:
        assert e["rooms"] == [3], f"Effect outside room 3: {e}"
    if e.get("type") == "SetWindowContent" and e.get("roomIndex") == 3:
        assert e["y"] == 0, f"Non-zero window routed to room 3: {e}"
    if e.get("y") == 0:
        assert e["type"] == "SetWindowContent", f"Unexpected window 0 event: {e}"

out = {
    "title": orig_doc["title"],
    "beatsPerBar": BEATS_PER_BAR,
    "offsetMs": OFFSET_MS,
    "primaryBackdrop": True,
    "smoothMoves": True,
    "events": EVENTS,
}
CHART_PATH.write_text(
    json.dumps(out, ensure_ascii=False, separators=(",", ":")).replace('},{"bar"', '},\n{"bar"'),
    encoding="utf-8",
)
print(f"Wrote {CHART_PATH} | events={len(EVENTS)} | texts={_uid} | size={CHART_PATH.stat().st_size} bytes")
