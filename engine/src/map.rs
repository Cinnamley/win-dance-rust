use crate::{chart, easing};
use std::path::{Path, PathBuf};
// Lite keeps timed text, room flashes and filters without decoration assets.
pub fn prepare(c: chart::Chart) -> chart::Chart {
    prepare_layers(c, false)
}

fn prepare_layers(mut c: chart::Chart, deco: bool) -> chart::Chart {
    use chart::EventKind::*;

    if !deco { c.decorations.clear(); }
    // Keep the map timing and endpoints. Only direct moves ease to a stop
    // without overshoot; dedicated shake, bounce and resize cues stay intact.
    let smooth = c.smooth_moves;
    for event in &mut c.events {
        if let NewWindowDance(d) = &mut event.kind {
            if smooth && d.preset == chart::DancePreset::Move {
                use easing::Ease;
                d.ease = match d.ease {
                    Ease::OutBack => Ease::OutCubic,
                    Ease::OutElastic => Ease::OutExpo,
                    other => other,
                };
            }
        }
    }
    use chart::VfxPreset::*;
    c.events.retain(|e| match &e.kind {
        MoveDecoration(_) | SetVisible { .. } => deco,
        SetVfxPreset(v) => deco || !matches!(
            v.preset,
            Blizzard
                | Confetti
                | ConfettiBurst
                | Diamonds
                | Embers
                | EyesSmall
                | Matrix
                | NumbersAbovePulses
                | Snow
        ),
        _ => true,
    });
    c.total_vfx_events = c
        .events
        .iter()
        .filter(|e| matches!(e.kind, SetVfxPreset(_)))
        .count();
    c
}

pub fn resolve(args: &[String]) -> Result<PathBuf, String> {
    let mut requested = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--test" | "--smoke" | "--windows-test" | "--menu" | "--reactive" | "--no-deco" | "--map-assets" | "--random-image" | "--user-windows" => continue,
            "--map" => {
                let path = it
                    .next()
                    .filter(|p| !p.starts_with('-'))
                    .ok_or("--map needs a name or path")?;
                if requested.replace(path).is_some() {
                    return Err("Choose one map".into());
                }
            }
            value if !value.starts_with('-') && requested.is_none() => requested = Some(arg),
            _ => return Err(format!("Unexpected argument: {arg}")),
        }
    }
    if let Some(path) = requested.map(PathBuf::from).filter(|p| p.exists()) {
        return Ok(if path.is_dir() {
            path.join("chart.json")
        } else {
            path
        });
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let roots = exe
        .ancestors()
        .skip(1)
        .take(3)
        .map(|p| p.join("maps"))
        .chain(std::iter::once(PathBuf::from("maps")));
    for root in roots {
        let name = match requested {
            Some(value) => value.clone(),
            None => match std::fs::read_to_string(root.join("default.txt")) {
                Ok(name) => name.trim_start_matches('\u{feff}').trim().to_owned(),
                Err(_) => continue,
            },
        };
        let path = root.join(&name).join("chart.json");
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(format!(
        "Cannot find map {:?}. Supply --map <folder> or set maps/default.txt.",
        requested
    ))
}

pub fn load(path: &Path, enable_deco: bool) -> Result<(chart::Chart, Vec<u8>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let chart = chart::load_chart(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    if !chart.unknown_vfx.is_empty() {
        return Err(format!("Unknown VFX: {:?}", chart.unknown_vfx));
    }
    if !matches!(
        Path::new(&chart.song_file)
            .components()
            .collect::<Vec<_>>()
            .as_slice(),
        [std::path::Component::Normal(_)]
    ) || !chart.song_file.to_ascii_lowercase().ends_with(".ogg")
    {
        return Err("PlaySong.song.filename must name an OGG file next to chart.json".into());
    }
    let audio = path.with_file_name(&chart.song_file);
    let music = std::fs::read(&audio).map_err(|e| format!("{}: {e}", audio.display()))?;
    if !music.starts_with(b"OggS")
        || !music[..music.len().min(4096)]
            .windows(7)
            .any(|w| w == b"\x01vorbis")
    {
        return Err(format!("{}: expected Ogg Vorbis", audio.display()));
    }
    // The map may describe sprites, but only the player can enable them.
    let deco = enable_deco && chart.deco_layer;
    Ok((prepare_layers(chart, deco), music))
}

#[test]
fn timing_is_per_map_and_offset_is_applied_once() {
    let c = chart::load_chart(br#"{"beatsPerBar":4,"offsetMs":125,"events":[
        {"type":"PlaySong","bpm":120,"song":{"filename":"test.ogg"}},
        {"type":"TagAction","Action":"Run","Tag":"jump","bar":2,"beat":1},
        {"type":"NewWindowDance","tag":"jump","y":1,"beat":1.5,"preset":"Move","position":[20,50]}]}"#).unwrap();
    assert_eq!(c.events.len(), 2);
    assert_eq!(c.events[1].time_sec, 2.375);
    assert_eq!(c.end_sec, 2.375);
    assert!(!c.primary_backdrop);
}

#[test]
fn missing_map_argument_is_not_a_request_to_play() {
    assert!(resolve(&["--map".into()]).is_err());
    assert!(resolve(&["--typo".into()]).is_err());
}

#[test]
fn reactive_flag_can_appear_on_either_side_of_map() {
    let expected = PathBuf::from(".").join("chart.json");
    for args in [["--reactive", "--map", "."], ["--map", ".", "--reactive"]] {
        assert_eq!(resolve(&args.map(String::from)).unwrap(), expected);
    }
    assert!(resolve(&["--map".into(), "--reactive".into()]).is_err());
}
