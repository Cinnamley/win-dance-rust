# Map format and choreography

A map folder contains UTF-8 `chart.json` and its Ogg Vorbis song. Use one constant BPM per map. The file below is a valid two-bar fragment for a song named `song.ogg`.

```json
{
  "title": "Crossfade",
  "beatsPerBar": 4,
  "offsetMs": 125,
  "primaryBackdrop": true,
  "smoothMoves": true,
  "events": [
    {"bar":1,"beat":1,"type":"PlaySong","song":{"filename":"song.ogg","volume":60},"bpm":120},
    {"bar":1,"beat":1,"type":"SetWindowContent","y":0,"contentMode":"Room","roomIndex":3},
    {"bar":1,"beat":1,"type":"CustomFlash","rooms":[3],"background":true,"endColor":"10263F","endOpacity":45,"duration":2,"ease":"InOutSine"},
    {"bar":1,"beat":1,"type":"SetWindowContent","y":1,"contentMode":"Room","roomIndex":1},
    {"bar":1,"beat":1,"type":"WindowResize","y":1,"scale":[0.58,0.18],"zoomMode":"Fit","duration":0},
    {"bar":1,"beat":1,"type":"RenameWindow","y":1,"action":"Set","text":"Crossfade"},
    {"bar":1,"beat":1,"type":"NewWindowDance","y":1,"preset":"Move","position":[25,50],"easingDuration":0},
    {"bar":1,"beat":1,"type":"HideWindow","y":1,"show":true,"transparent":true,"frameless":false},
    {"bar":1,"beat":3,"type":"NewWindowDance","y":1,"preset":"Move","position":[75,50],"easingDuration":2,"ease":"InOutSine"},
    {"bar":1,"beat":1,"tag":"win","type":"NewWindowDance","y":1,"preset":"Move","position":[50,50],"easingDuration":2,"ease":"InOutCubic"},
    {"bar":2,"beat":1,"type":"TagAction","Action":"Run","Tag":"win"},
    {"bar":2,"beat":3,"type":"HideWindow","y":1,"show":false},
    {"bar":2,"beat":3,"type":"CustomFlash","rooms":[3],"background":true,"endOpacity":0,"duration":1.8,"ease":"InOutSine"}
  ]
}
```

## Cinematic staging

- The player applies effects to rooms. Window 0 starts on room 1 in backdrop mode. Route it to room 3 immediately, then keep room 3 exclusive to window 0. Use explicit rooms for every effect, including tag children. Keep the backdrop transparent and avoid opaque fullscreen cuts.
- For a native title bar over a clear client, assign an empty room, set transparent true and frameless false, then animate RenameWindow. For free-floating letters use a transparent frameless window with its own text room. OnTop is room 4 and is independent of the fullscreen backdrop.
- For a moving trail, sample a cubic Hermite path every quarter beat, more finely on fast turns. Match tangents at interior points. Send each destination as a Linear Move starting at the previous sample time with duration equal to the sample interval. Offset followers by a fraction of a beat, adjust depth using ReorderWindows, then merge them cleanly. Shorten or remove the trail during vocals.
- For a reference, inspect Nimbasa CORE bars 17–20 for delayed lettering, 33–40 for words and captions, 49–56 for a line of native windows and 99 onward for the release. Adapt these techniques to the new song.

## Timing

- Bar and beat start at 1. Seconds = offsetMs / 1000 + ((bar − 1) × beatsPerBar + beat − 1) × 60 / bpm. At 120 BPM with 125 ms offset, the move above starts at 1.125 s and lands at 2.125 s. Fractional beats are valid. A positive offset delays the timeline while audio starts at zero. The player exits at audio EOF.
- Write `beatsPerBar` explicitly. Omission uses the legacy eight-beat grid. `PlaySong.song.volume` ranges from 0 to 100. The filename is a basename in the same folder. Multiple tempo changes and looping are unsupported.
- Events at the same time execute in source order. Configure a window before showing it. Tag definitions use lowercase `tag` and local time starting at bar 1 beat 1. Calls use uppercase `Tag` and `Action` exactly. For names in `relativeTags` the engine subtracts the first event beat in that group. Never recursively call the same tag. An undefined tag does nothing and appears in the test report.
- Converting seconds to a grid uses `b = (seconds - offsetMs / 1000) * bpm / 60`, `bar = floor(b / beatsPerBar) + 1`, `beat = b % beatsPerBar + 1`. Check the grid at several points. A constant error suggests an offset correction, while increasing error suggests tempo drift.

## Window controls

`y` selects a player window from 0 through 7. Coordinates use screen percentages from the lower left. The center is [50,50]. Negative values and values above 100 are valid. Keep trajectories beyond the viewport. See Still Shining bars 42–45 for exits and re-entry. Window 0 starts visible on room 0 unless `primaryBackdrop` is true, which starts it as a fullscreen transparent room 1 backdrop. A resize of window 0 exits that mode unless its scale is [2.75,2.75]. Set `smoothMoves` true to replace OutBack and OutElastic on direct moves with non-overshooting curves.

| Event | Controls and practical use |
| --- | --- |
| NewWindowDance | `preset:"Move"`, `position:[x,y]`, `reference:"Center"`, `easingDuration` in beats, `ease:"InOutSine"`. Use null on a position axis to leave it unchanged in a continuing Move. A duration of zero jumps immediately. |
| NewWindowDance | `preset:"Ellipse"`, `useCircle:true`, `amplitude:15`, `speed:25`, `angle:0` makes one clockwise revolution per four beats at 15% of the shorter display dimension. For distinct radii use `useCircle:false` and `amplitudeVector:[x,y]` in percent of width and height. Use `samePresetBehavior:"Keep"` to continue phase or `"Reset"` to restart. |
| NewWindowDance | `Wrap` travels across screen edges. `Sway` alternates along an angle. `ShakePer` uses amplitudeVector, frequency and period. Use the matching preset implementations in engine/src/choreo.rs for specialized cues. |
| WindowResize | `scale:[sx,sy]` multiplies base dimensions. `duration` uses beats. `zoomMode:"Fit"` keeps all content, `"Fill"` crops, `"None"` leaves zoom independent. Use `pivotMode:"AnchorEdge"` with `anchorType:"LeftEdge"`, RightEdge, TopEdge or BottomEdge to hold an edge. At or below 0.01 on either axis, the window is temporarily hidden. |
| HideWindow | `show:true` reveals a window. `show:false` hides it until explicitly shown again. `frameless` removes native chrome and `transparent` controls background transparency. A fully transparent empty room is invisible. |
| RenameWindow | `action:"Set"` or `"Append"` uses `text`. `"Reset"` restores the map title. |
| ReorderWindows | `order:[1,0,2,3,4,5,6,7]` puts 1 in front. The fullscreen backdrop stays behind. |

## Rooms, lyrics and effects

- `SetWindowContent` routes a window to `contentMode:"Room"` and `roomIndex` 0 through 3, or `contentMode:"OnTop"` for room 4. Set `position` and `zoom` (100 = 1×) to select a viewport. `MoveCamera` affects all windows displaying its `rooms` with `cameraPosition`, `zoom`, `duration` and `ease`. A hidden room will not become visible just because its camera moves.
- `FloatingText` uses a unique integer `id`, `rooms`, `text`, `textPosition`, `size`, `anchor`, `color` and `mode`. In JSON text use slash for syllables, `\n` for a new cue and `\\n` for a visible line break. The first syllable appears immediately. Each `AdvanceText` with matching id reveals one more step. One extra advance finishes the cue unless mode is Never. Simultaneous lyrics need distinct IDs. Use distinct rooms for independent text, or crop a shared room with separate viewports. OnTop switches to a transparent overlay during active lyrics.
- `CustomFlash` accepts `rooms`, background, startColor and endColor as six hex digits, opacity endpoints in percent, duration and ease. Foreground covers lyrics. Background flash does not apply to room 4. Pair `SetVFXPreset` with `preset:"GlitchObstruction"` and `enable:true` with an explicit `enable:false` in the same rooms.
- The Windows player loads typed PNGs with `decoLayer:true`. Follow [the asset examples](assets.md). Only Lite or disabled decoration mode omits decorative sprites, Move, SetVisible, Blizzard, Confetti, ConfettiBurst, Diamonds, Embers, EyesSmall, Matrix, NumbersAbovePulses and Snow. Use NewWindowDance for actual window movement. Inspect `engine/src/chart.rs` and `engine/src/map.rs` for the active vocabulary. Unsupported event types may be skipped. Check source keys and rendered results, not only the event count.
