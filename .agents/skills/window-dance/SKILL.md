---
name: window-dance
description: Create, edit, and test cinematic Window Dance maps for this Rust player. Use for song mapping, continuous window choreography, BPM and offsets, fullscreen effects, native title bars and word-timed lyrics.
---

# Window Dance

Work from the repository root containing `engine/src` and `maps`. For a new song, create a new folder. Keep the engine, existing songs and `maps/default.txt` intact unless the user asks to change them. Only choreograph windows created by this player.

Read [Map format and choreography](references/map.md) before writing events. Use a case-sensitive JSON reader. The keys `Tag` and `tag` have different meanings.

## Default direction for this project

Unless the user specifies another direction, follow the cinematic pacing of `maps/still-shining/chart.json` and the implementation in `maps/nimbasa-core/chart.json` (V4). Inspect a transition, a vocal phrase and a release from those maps. Still Shining uses different room routing. Follow the fullscreen rule below even when a reference uses effects on side windows. Use `first-dance` only for basic syntax.

- Plan shots from the music. Alternate a quiet opening, buildup, movement led by one window, a clear vocal focus, and a deliberate release where the arrangement supports them. Change framing on phrase boundaries. Give returning sections a new entrance, direction or foreground. Avoid looping the same formation, countdowns, arbitrary symbols and repeated title cards.
- **Fullscreen effects only.** Set `primaryBackdrop:true` and `smoothMoves:true`. Reserve window 0 for a transparent fullscreen backdrop and explicitly route it to room 3 at beat one. Keep all VFX, flashes including background fills, filters, color changes and camera moves in room 3. Never route a smaller window to it. Leave window 0 unresized and stationary.
- Use windows 1–7 for clean typography, native title bars and movement. Stage entrances, overlaps, title changes, exchanges of foreground and regrouping. Use a reusable `win` tag for a recurring movement phrase. Keep supporting windows free of beat-by-beat resizing, shakes, rapid changes of direction and repetitive bouncing.
- Keep velocity through intermediate points. Use phase-continuous arcs or a smooth curve sampled as short linear moves. Vary timing between lead and followers. Reserve easing to rest for intentional landings. Leave space to read and let the scene settle before the next cut.
- For vocals, find matching lyrics when available and check them against the supplied recording. Otherwise transcribe audible words from the track. Time the words to the actual remix, including cuts, repeats and held syllables. Skip unclear fragments. Keep native captions at or behind the revealed word. Instrumentals need no invented lyrics.

## Build a dance from music

1. Establish the tempo, meter, first downbeat and song duration from the supplied track or the user's beat grid. Check the first, middle and final phrases for drift. For an unknown tempo, measure the elapsed seconds between two downbeats spanning N beats and use `60 * N / seconds`. Identify verse, build, drop and release by listening or inspecting the audio. Avoid claiming a musical section based on a timer alone.
2. If needed, convert the supplied audio to a separate Ogg Vorbis file, preserve the original and verify duration and alignment. For a new song, supply measured timing to the generator. It creates a fullscreen layer and two moving windows. Replace the starter choreography with shots tailored to the recording.

```powershell
python .agents/skills/window-dance/scripts/new_map.py my-song "D:\Music\song.ogg" --bpm 120 --meter 4 --offset-ms 125 --title "My Song"
```

3. Edit `maps/my-song/chart.json`. Start moves early enough to land on musical cues. Keep windows on screen except for intentional exits. Resolve the lead at center, hide supporting windows and fade the overlay before EOF. Avoid rapid fullscreen strobing.

## Check before playback

Use the existing player. Build with `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1` if absent or after changing Rust. Map edits need only a restart.

```powershell
$started = Get-Date
$job = Start-Process .\bin\WindowDance.exe -ArgumentList '--test --map my-song' -WindowStyle Hidden -PassThru -Wait
if ($job.ExitCode -ne 0) { throw (Get-Content .\bin\map-error.txt -Raw) }
if ((Get-Item .\bin\standalone-test.txt).LastWriteTime -lt $started) { throw 'Stale report' }
Get-Content .\bin\standalone-test.txt
```

Confirm the intended title, BPM, meter, matching event totals and no unresolved tags on a new map. Check the final cue against the actual audio length. A timeline test does not prove visual quality or sync.

Audit room routing inside tags too. Verify every effect targets only room 3, no smaller window ever displays room 3 and no resize disables the backdrop. Check captions for spoilers and paths for discontinuities. Sample the intro, busiest transition, vocals and outro in separate render checks. Report errors and observed FPS, and distinguish hidden tests from watching playback with sound.

For an isolated render check, run `--smoke --map my-song` with process environment `SS_HIDDEN_TEST=1` and `SS_REALTIME_TEST=1`. Optionally set `SS_SMOKE_START_BAR` to sample a later bar. This shifts the simulation only. Run sequentially because reports share a filename. Report tested sections and remaining limitations. For normal playback use `.\bin\WindowDance.exe --map my-song`. Escape exits, Space toggles pause, M toggles mute.
