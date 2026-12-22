use super::*;
const CHART_BYTES: &[u8] = include_bytes!("../../maps/still-shining/chart.json");
fn lite_chart() -> chart::Chart {
    map::prepare(chart::load_chart(CHART_BYTES).unwrap())
}

#[test]
fn check_primary_and_draw_order() {
    for (w, h) in [(1366., 768.), (1920., 1080.), (2560., 1440.)] {
        let mut e = GameEngine::new(chart::load_chart(CHART_BYTES).unwrap(), w, h);
        for (a, b) in e.decorations.iter().zip(&e.chart.decorations) {
            assert_eq!(a.def.id, b.id);
        }
        assert_eq!(e.windows[0].room_index, 1);
        let mut transitions = 0;
        let mut prev = true;
        for i in 0..e.chart.events.len() {
            let time = e.chart.events[i].time_sec;
            e.update(time);
            if prev != e.backdrop {
                transitions += 1;
                prev = e.backdrop;
            }
            if e.backdrop {
                let r = display_rect(&mut e.windows[0], time, e.backdrop);
                assert_eq!((r.x, r.y, r.w, r.h), (0, 0, w as u32, h as u32));
                assert_eq!(e.ordered_windows().last(), Some(&0));
            } else {
                assert_eq!(e.ordered_windows(), e.z_order);
            }
        }
        assert!(transitions >= 4);
    }
}

#[test]
fn lite_respects_chart_windows_and_lyric_rooms() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    assert!(e.decorations.is_empty());
    let mut seen = [false; NUM_ROOMS];
    let mut shared = false;
    for i in 0..e.chart.events.len() {
        let t = e.chart.events[i].time_sec;
        e.update(t);
        let routing = |e: &GameEngine| {
            e.windows
                .each_ref()
                .map(|w| (w.visible, w.room_index, w.frameless))
        };
        let before = (routing(&e), e.backdrop);
        e.lite_layout();
        assert_eq!(before, (routing(&e), e.backdrop));
        let overlay = e
            .room_texts(engine::ON_TOP_ROOM)
            .any(|txt| txt.alpha(t) > 0.004);
        for w in &e.windows[1..] {
            assert_eq!(
                w.uses_overlay(),
                w.frameless || (overlay && w.room_index == 4)
            );
        }
        for text in e.texts.values() {
            for ri in 0..NUM_ROOMS {
                assert_eq!(
                    e.room_texts(ri).any(|x| x.id == text.id),
                    text.rooms.contains(&ri)
                );
                if text.rooms.contains(&ri) && text.alpha(t) > 0.0 {
                    let n = e
                        .windows
                        .iter()
                        .filter(|w| w.visible && w.room_index == ri as i32)
                        .count();
                    seen[ri] |= n > 0;
                    shared |= n > 1;
                }
            }
        }
    }
    assert_eq!(seen, [true, true, false, true, true]);
    assert!(shared);
    assert_eq!(e.total_vfx_applied, e.chart.total_vfx_events);
}

#[test]
fn overlay_keeps_native_alpha() {
    let mut out = [0u32; 6];
    scale_overlay(
        &mut out,
        6,
        &[12, 1, 35, 0, 10, 20, 30, 128, 255, 255, 255, 255],
        3,
        1,
        [0, 0, 6, 1],
    );
    assert_eq!(out, [0, 0, 0x801e140a, 0x801e140a, u32::MAX, u32::MAX]);
    scale_overlay(&mut out, 6, &[], 3, 1, [0, 0, 6, 1]);
    assert_eq!(out, [0; 6]);
}

#[test]
fn split_windows_show_only_their_own_lyric_pixels() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    let mut raster = text::TextRasterizer::new();
    for (bar, ids) in [(19, [17, 19]), (63, [38, 39])] {
        let t = ((bar - 1) as f64 * 8.0 + 7.6) * e.crotchet;
        e.update(t);
        e.lite_layout();
        for (slot, index) in [3, 5].into_iter().enumerate() {
            let d = &mut e.windows[index];
            let r = display_rect(d, t, e.backdrop);
            assert!(d.visible && d.room_index == 3 && d.uses_overlay());
            let [x, y, w, h] = room_projection(d, &e.rooms[3].camera, t, r.w as i32, r.h as i32, e.backdrop);
            assert_eq!(w * 9, h * 16);
            for (line, id) in ids.iter().enumerate() {
                assert!(raster.draw_room_texts(std::iter::once(&e.texts[id]), t));
                let mut pixels = vec![0u32; (r.w * r.h) as usize];
                scale_overlay(
                    &mut pixels,
                    r.w as usize,
                    &raster.buffer,
                    text::TEXT_W as usize,
                    text::TEXT_H as usize,
                    [x, y, w, h],
                );
                assert_eq!(pixels.iter().any(|p| *p != 0), slot == line);
                let mut visible = 0;
                let mut total = 0;
                for (i, pixel) in raster.buffer.chunks_exact(4).enumerate() {
                    if pixel[3] == 0 {
                        continue;
                    }
                    total += 1;
                    let px = x + (i as i32 % text::TEXT_W as i32) * w / text::TEXT_W as i32;
                    let py = y + (i as i32 / text::TEXT_W as i32) * h / text::TEXT_H as i32;
                    if (0..r.w as i32).contains(&px) && (0..r.h as i32).contains(&py) {
                        visible += 1;
                    }
                }
                assert!(total > 0);
                assert_eq!(
                    visible,
                    if slot == line { total } else { 0 },
                    "bar {bar} window {index} lyric {id}"
                );
            }
        }
    }
}

#[test]
fn on_top_lyrics_switch_to_alpha_and_restore_captions() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    let mut ids = std::collections::BTreeSet::new();
    let mut restored = 0;
    let mut was_overlay = false;
    for i in 0..e.chart.events.len() {
        let t = e.chart.events[i].time_sec;
        e.update(t);
        e.lite_layout();
        let w = &e.windows[1];
        if w.visible && w.lyric_overlay {
            assert!(w.is_transparent());
            assert_eq!(w.room_index, 4);
            ids.extend(e.room_texts(4).map(|text| text.id));
        }
        if was_overlay && !w.uses_overlay() {
            restored += 1;
        }
        was_overlay = w.lyric_overlay;
    }
    assert_eq!(ids.into_iter().collect::<Vec<_>>(), [13, 15, 16, 37, 42]);
    assert!(restored >= 2);
}

#[test]
fn collapsed_windows_stay_hidden_until_they_expand() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    let mut collapsed = [false; engine::NUM_WINDOWS];
    let mut returned = 0;
    for i in 0..e.chart.events.len() {
        let t = e.chart.events[i].time_sec;
        e.update(t);
        e.lite_layout();
        for d in &mut e.windows {
            display_rect(d, t, e.backdrop);
            if !d.visible {
                assert!(!d.should_present());
            } else if (0..2).any(|a| d.view_size[a] / d.base_view_size[a] <= 0.010001) {
                assert!(!d.should_present());
                collapsed[d.id] = true;
            } else if d.should_present() && collapsed[d.id] {
                returned += 1;
                collapsed[d.id] = false;
            }
        }
    }
    assert!(returned > 0);
    assert!(e.windows[1..].iter().all(|w| !w.should_present()));
}

#[test]
fn native_frame_changes_follow_map_even_when_no_lyrics_are_active() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    let mut expected = [false; engine::NUM_WINDOWS];
    expected[0] = true;
    let mut cursor = 0;
    while cursor < e.chart.events.len() {
        let t = e.chart.events[cursor].time_sec;
        e.update(t);
        for ev in &e.chart.events[cursor..e.cursor] {
            if let chart::EventKind::HideWindow(h) = &ev.kind {
                if let Some(f) = h.frameless {
                    expected[h.window] = f;
                }
            }
        }
        cursor = e.cursor;
        e.lite_layout();
        for w in &e.windows {
            assert_eq!(w.frameless, expected[w.id]);
            assert_eq!(w.uses_overlay(), expected[w.id] || w.lyric_overlay);
        }
    }
}

#[test]
fn lite_direct_moves_stop_at_the_requested_destination() {
    let chart = lite_chart();
    for event in chart.events {
        if let chart::EventKind::NewWindowDance(d) = event.kind {
            if d.preset == chart::DancePreset::Move && d.easing_duration > 0.0 {
                for step in 0..=100 {
                    assert!(d.ease.eval(step as f64 / 100.) <= 1.000001);
                }
            }
        }
    }
}

#[test]
fn lite_retains_flash_tags_and_glitch_switches() {
    use chart::{EventKind::*, VfxPreset};
    let c = lite_chart();
    let flashes = c
        .events
        .iter()
        .filter(|e| matches!(e.kind, CustomFlash(_)))
        .count();
    assert_eq!(flashes, 286); // 168 direct plus 118 expanded from tags
    let mut e = GameEngine::new(c, 1920., 1080.);
    let mut switches = [0; 2];
    for i in 0..e.chart.events.len() {
        let ev = &e.chart.events[i];
        let SetVfxPreset(v) = &ev.kind else { continue };
        if v.preset != VfxPreset::GlitchObstruction {
            continue;
        }
        let (t, enabled, rooms) = (ev.time_sec, v.enable, v.rooms.clone());
        switches[enabled as usize] += 1;
        e.update(t);
        for ri in rooms {
            let vfx = &e.rooms[ri].vfx;
            assert_eq!(vfx.glitch_obstruction.get(t), if enabled { 1. } else { 0. });
            if enabled {
                assert!(vfx.has_active_effect(t));
            }
        }
    }
    assert_eq!(switches, [11, 11]);
}

#[test]
fn chart_flash_fades_in_the_target_room_only() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    let beat = e.crotchet;
    e.update(16.0 * beat);
    let alpha = |e: &GameEngine, room: usize| e.rooms[room].fg_flash.rgba(e.now_sec)[3];
    assert_eq!(alpha(&e, 1), 1.0);
    for ri in [0, 2, 3, 4] {
        assert_eq!(alpha(&e, ri), 0.0);
    }
    e.update(17.0 * beat);
    assert!(alpha(&e, 1) > 0. && alpha(&e, 1) < 1.);
    e.update(18.01 * beat);
    assert_eq!(alpha(&e, 1), 0.);
}

#[test]
fn all_four_camera_events_compose_with_centered_zoom() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    let times: Vec<_> = e
        .chart
        .events
        .iter()
        .filter(|ev| matches!(ev.kind, chart::EventKind::MoveCamera(_)))
        .map(|ev| ev.time_sec)
        .collect();
    assert_eq!(times.len(), 4);
    for &t in &times[..2] {
        e.rooms[0].camera.zoom = easing::Tween::new(2.);
        e.rooms[0].camera.x = easing::Tween::new(0.);
        e.rooms[0].camera.y = easing::Tween::new(0.);
        e.update(t);
        let c = &e.rooms[0].camera;
        assert_eq!((c.x.get(t), c.y.get(t), c.zoom.get(t)), (50., 50., 1.));
    }
    let mut w = choreo::WindowDancer::new(1, 1920., 1080.);
    w.cam_scale = easing::Tween::new(2.);
    e.update(times[2]);
    for ri in [0, 2] {
        assert_eq!(
            room_projection(&w, &e.rooms[ri].camera, times[2], 704, 396, false),
            [-704, -396, 2112, 1188]
        );
    }
    assert_eq!(e.rooms[1].camera.zoom.get(times[2]), 1.);
    let mid = times[3] + 2. * e.crotchet;
    e.update(mid);
    assert!((1.0..1.5).contains(&e.rooms[2].camera.zoom.get(mid)));
    let end = times[3] + 4. * e.crotchet;
    e.update(end);
    for ri in [0, 2] {
        assert_eq!(
            room_projection(&w, &e.rooms[ri].camera, end, 704, 396, false),
            [-352, -198, 1408, 792]
        );
    }
}

#[test]
fn circular_and_elliptical_orbits_have_the_requested_radii() {
    let c = lite_chart();
    let mut counts = [0; 2];
    for event in &c.events {
        let chart::EventKind::NewWindowDance(d) = &event.kind else {
            continue;
        };
        if d.preset != chart::DancePreset::Ellipse {
            continue;
        }
        counts[d.use_circle as usize] += 1;
        let mut ev = d.clone();
        ev.easing_duration = 0.;
        ev.pos_x = Some(50.);
        ev.pos_y = Some(50.);
        ev.angle = Some(0.);
        ev.speed = Some(25.);
        for (width, height) in [(1920., 1080.), (1080., 1920.), (2560., 1080.)] {
            let mut w = choreo::WindowDancer::new(ev.window, width, height);
            w.apply_dance(&ev, 0., 1.);
            let a = w.update(0.);
            let b = w.update(1.);
            let rx = a.x as f64 + a.w as f64 / 2. - width / 2.;
            let ry = b.y as f64 + b.h as f64 / 2. - height / 2.;
            if ev.use_circle {
                assert!((rx - ry).abs() < 1.0);
                assert!((rx - width.min(height) * ev.amp_x.unwrap() / 100.).abs() <= 0.5);
            } else {
                assert!((rx - width * ev.amp_x.unwrap() / 100.).abs() <= 0.5);
                assert!((ry - height * ev.amp_y.unwrap() / 100.).abs() <= 0.5);
            }
        }
    }
    assert_eq!(counts, [2, 76]);
}

#[test]
fn preserve_chart_alpha_and_black_flashes() {
    let mut e = GameEngine::new(lite_chart(), 1920., 1080.);
    let mut flags = [false; engine::NUM_WINDOWS];
    flags[0] = true;
    let mut idx = 0;
    while idx < e.chart.events.len() {
        let t = e.chart.events[idx].time_sec;
        e.update(t);
        for event in &e.chart.events[idx..e.cursor] {
            if let chart::EventKind::HideWindow(h) = &event.kind {
                if let Some(alpha) = h.transparent {
                    flags[h.window] = alpha;
                }
            }
        }
        idx = e.cursor;
        e.lite_layout();
        for w in &e.windows {
            assert_eq!(w.transparent, flags[w.id]);
            assert_eq!(w.is_transparent(), flags[w.id] || w.lyric_overlay);
        }
    }
    let mut keyed = KeyedRoom::default();
    assert_eq!(
        keyed.prepare(&[0, 0, 0, 0, 0, 0, 0, 255], 1),
        &[0, 0, 0, 0, 1, 0, 0, 255]
    );
}

#[test]
fn glitch_preserves_empty_frames_and_filters_visible_content() {
    let mut v = engine::RoomVfx::default();
    assert!(!v.generates_pixels(0.));
    v.glitch_obstruction = easing::Tween::new(1.);
    assert!(v.has_active_effect(0.));
    assert!(!v.generates_pixels(0.));
    v.glitch_obstruction = easing::Tween::new(0.);
    assert!(!v.generates_pixels(0.));
    let mut flash = engine::FlashState::default();
    flash.trigger(
        Some([1., 0., 0., 1.]),
        Some([0., 0., 1., 1.]),
        Some(100.),
        Some(0.),
        0.,
        4.,
        easing::Ease::Linear,
    );
    assert_eq!(flash.rgba(2.), [0.5, 0., 0.5, 0.5]);
}

#[test]
fn lyrics_replace_previous_cue_and_clear() {
    let chart = crate::chart::load_chart(CHART_BYTES).unwrap();
    let mut engine = GameEngine::new(chart, 1920., 1080.);
    let mut last = 0;
    for i in 0..engine.chart.events.len() {
        let time = engine.chart.events[i].time_sec;
        engine.update(time);
        for txt in engine.texts.values() {
            if txt.id == 2 {
                last = last.max(txt.current_step);
                assert!(txt.visible_lines().len() <= 1);
            }
        }
    }
    assert!(last >= 3);
    engine.update(engine.chart.end_sec + 10.);
    assert!(
        engine.texts.is_empty(),
        "uncleared ids {:?}",
        engine.text_order
    );
}

#[test]
fn chart_loads_all_vfx_and_nested_tags() {
    let bytes = CHART_BYTES;
    let ch = chart::load_chart(bytes).expect("chart loads");
    assert!(
        ch.unknown_vfx.is_empty(),
        "unknown VFX: {:?}",
        ch.unknown_vfx
    );
    // Old ShiningRust ran 535 + skipped 266 = 801 VFX calls; recursive TagAction expansion (shining -> textshowfx_noW) recovers +120 more -> 921 total, 0 skipped!
    assert_eq!(ch.total_vfx_events, 921, "unexpected vfx count");
    assert!(
        ch.events.len() > 4300,
        "expected expanded timeline, got {}",
        ch.events.len()
    );
}

#[test]
fn shining_layers_keep_timing_and_remove_shadow_duplicates() {
    let path = std::path::Path::new("maps/still-shining/chart.json");
    let (mut c,_) = map::load(path,true).unwrap();
    assert!(c.jizura_lyrics && c.deco_layer);
    assert_eq!(assets::deco_images(path, &mut c).len(), 11);
    assert_eq!(c.decorations.len(), 13);
    let mut game = GameEngine::new(c,1920.,1080.);
    let mut mask = text::TextRasterizer::new();
    let t = (10.*8.+0.6)*game.crotchet;
    game.update(t);
    assert_eq!(mask.lyric_mask(game.room_texts(3),t),1);
    let next = (10.*8.+1.1)*game.crotchet;
    game.update(next);
    assert_eq!(mask.lyric_mask(game.room_texts(3),next),1);
    let mut pixels = mask.buffer.chunks_exact(4);
    assert!(pixels.clone().any(|x| x[0]>200 && x[3]>0));
    assert!(pixels.any(|x| x[0]==0 && x[3]>0));
    let t = (12.*8.+2.1)*game.crotchet;
    game.update(t);
    assert_eq!(mask.lyric_mask(game.room_texts(3),t),1);
    let mut shown = false;
    for i in 0..game.chart.events.len() {
        let at = game.chart.events[i].time_sec;
        if at <= t { continue; }
        game.update(at);
        shown |= game.decorations.iter().any(|d| d.visible);
    }
    assert!(shown);
}

#[test]
fn disabling_map_art_does_not_change_lyrics() {
    let path = std::path::Path::new("maps/still-shining/chart.json");
    let (mut c,_) = map::load(path,false).unwrap();
    assert!(c.deco_layer && c.jizura_lyrics);
    assert!(c.decorations.is_empty());
    assert!(assets::deco_images(path, &mut c).is_empty());
    assert!(!c.events.iter().any(|e| matches!(&e.kind,
        chart::EventKind::MoveDecoration(_) | chart::EventKind::SetVisible { .. })));
    let mut game = GameEngine::new(c,1920.,1080.);
    game.update(27.01);
    assert!(game.room_texts(3).any(|t| t.visible_lines().join("") == "Glitter"));
    let mut lib = assets::AssetLibrary::scan(None,false);
    assert!(lib.is_empty());
    assert!(lib.pick_different(Some("missing.png"), None).is_none());
}

#[test]
fn typed_decorations_use_room_layout_and_song_time() {
    use chart::AssetClass::*;
    let chart = chart::load_chart(CHART_BYTES).unwrap();
    let classes: std::collections::HashSet<_> =
        chart.decorations.iter().map(|d| d.asset_class).collect();
    assert_eq!(classes.len(), 11);
    let sample = |class, size, scale: [f64; 2], t| {
        let def = chart.decorations.iter().find(|d| d.asset_class == class).unwrap();
        let mut d = engine::DecorationState::new(def.clone());
        d.visible = true;
        d.shown_at = 2.0;
        d.sx = easing::Tween::new(scale[0]);
        d.sy = easing::Tween::new(scale[1]);
        deco::frame(&d, size, t, 0.5).unwrap()
    };
    let grid = sample(Grid, [16.; 2], [22.; 2], 2.);
    assert_eq!(grid.repeat, [22.; 2]);
    assert_eq!(grid.rect[2], 352.);
    let ribbon = sample(Ribbon, [64., 16.], [1., 25.], 2.);
    assert_eq!(ribbon.rect[2..], [352., 198.]);
    assert!(ribbon.repeat[0] > 3. && ribbon.repeat[1] > 6.);
    let later = sample(Ribbon, [64., 16.], [1., 25.], 2.5);
    assert!((later.scroll[0] - ribbon.scroll[0] - 0.0625).abs() < 0.0001);
    let halo = sample(Halo, [64.; 2], [5.5; 2], 2.);
    assert_eq!(halo.rect[2..], [352., 352.]);
    for class in [Grain, Haze] {
        assert_eq!(sample(class, [192.; 2], [2.; 2], 2.).rect[2..], [384., 384.]);
    }
    let near = sample(CloudNear, [352.,198.], [1.; 2], 3.);
    let far = sample(CloudFar, [352.,198.], [1.; 2], 3.);
    assert!(near.scroll[0] > far.scroll[0] && far.scroll[0] > 0.);
}

#[test]
fn unclassified_png_never_becomes_a_raw_sprite() {
    let mut doc: serde_json::Value = serde_json::from_slice(CHART_BYTES).unwrap();
    let defs = doc["decorations"].as_array_mut().unwrap();
    defs.retain(|d| d["filename"].is_string());
    defs[0].as_object_mut().unwrap().remove("assetClass");
    defs[1]["assetClass"] = "Unknown".into();
    let c = chart::load_chart(&serde_json::to_vec(&doc).unwrap()).unwrap();
    assert_eq!(c.decorations.len(), 11);
}

#[test]
fn shining_uses_all_thirteen_objects_during_playback() {
    let path = std::path::Path::new("maps/still-shining/chart.json");
    let (mut c, _) = map::load(path, true).unwrap();
    let images = assets::deco_images(path, &mut c);
    let mut game = GameEngine::new(c, 1920., 1080.);
    let mut drawn = std::collections::HashSet::new();
    for tick in 0..(277 * 30) {
        let t = tick as f64 / 30.;
        game.update(t);
        for d in &game.decorations {
            let (w, h, _) = &images[&d.def.filename];
            if let Some(f) = deco::frame(d, [*w as f32, *h as f32], t, game.crotchet) {
                assert!(f.rect.iter().all(|x| x.is_finite()));
                assert!(f.color[3] > 0. && f.color[3] <= 1.);
                drawn.insert(d.def.id.clone());
            }
        }
    }
    assert_eq!(drawn.len(), 13, "drawn objects: {drawn:?}");
    let ball = game.decorations.iter().find(|d| d.def.asset_class == chart::AssetClass::Ball).unwrap();
    assert!((ball.shown_at / game.crotchet - (73. * 8. + 5.5)).abs() < 0.001);
}

#[test]
fn ribbon_covers_the_room_before_and_after_rotation() {
    let mut game = GameEngine::new(chart::load_chart(CHART_BYTES).unwrap(), 1920., 1080.);
    for (t, vertical) in [(6., true), (27., false), (134., true), (145., false), (252., true)] {
        game.update(t);
        let ribbon = game.decorations.iter()
            .find(|d| d.def.asset_class == chart::AssetClass::Ribbon).unwrap();
        let f = deco::frame(ribbon, [64., 16.], t, game.crotchet).unwrap();
        assert_eq!(f.angle.cos().abs() > 0.9, vertical);
        let (w, h) = if vertical { (f.rect[2], f.rect[3]) } else { (f.rect[3], f.rect[2]) };
        assert!((w - 352.).abs() < 0.01 && (h - 198.).abs() < 0.01);
        assert!(f.repeat[0] >= 2. && f.color[3] < 0.2);
    }
}

#[test]
fn chart_art_reaches_the_shader_even_in_empty_rooms() {
    let path = std::path::Path::new("maps/still-shining/chart.json");
    let (c, _) = map::load(path, true).unwrap();
    assert_eq!(c.total_vfx_events, 921);
    assert_eq!(lite_chart().total_vfx_events, 903);
    let mut presets = std::collections::HashSet::new();
    for event in &c.events {
        let chart::EventKind::SetVfxPreset(v) = &event.kind else { continue };
        let mut fx = engine::RoomVfx::default();
        fx.apply(v, 1., 1./3.);
        if !fx.deco_effect_active(1.1) { continue; }
        assert!(fx.generates_pixels(1.1) && fx.has_active_effect(1.1));
        assert_eq!(fx.pack_uniforms(1.1, 1./3.).backdrop_fx[3], 1.);
        presets.insert(format!("{:?}", v.preset));
        fx.disable_all(1.2);
        assert!(!fx.deco_effect_active(1.2));
    }
    assert_eq!(presets.len(), 9, "{presets:?}");
}

#[test]
fn backdrop_art_covers_desktop_at_every_active_cue() {
    use chart::AssetClass::{Grid, Ribbon};
    for (width, height) in [(1366,768),(1920,1080),(2560,1440),(3440,1440),(1920,1200)] {
        let mut e = GameEngine::new(chart::load_chart(CHART_BYTES).unwrap(), width as f64, height as f64);
        let mut checked = 0;
        for idx in 0..e.chart.events.len() {
            let t = e.chart.events[idx].time_sec;
            e.update(t);
            for d in &e.decorations {
                if !d.visible || !matches!(d.def.asset_class, Grid | Ribbon) { continue; }
                let w = &e.windows[0];
                assert!(e.backdrop && w.visible && w.uses_overlay(), "at {t}");
                assert_eq!(d.def.rooms, vec![w.room_index as usize]);
                let camera = &e.rooms[w.room_index as usize].camera;
                let [x,y,rw,rh] = room_projection(w, camera, t, width, height, e.backdrop);
                assert!(x <= 0 && y <= 0 && x + rw >= width && y + rh >= height, "at {t}");
                checked += 1;
            }
        }
        assert!(checked > 100);
    }
}

#[test]
fn decoration_color_precedence_and_opacity() {
    use chart::AssetClass::*;
    let c = chart::load_chart(CHART_BYTES).unwrap();
    assert_eq!(c.decorations.iter().filter(|d| d.tint.is_some()).count(), 12);
    let ball = c.decorations.iter().find(|d| d.asset_class == Ball).unwrap();
    assert!(ball.tint.is_none());
    let mut doc: serde_json::Value = serde_json::from_slice(CHART_BYTES).unwrap();
    doc["colorPalette"][15] = "11223380".into();
    let c = chart::load_chart(&serde_json::to_vec(&doc).unwrap()).unwrap();
    let r = c.decorations.iter().find(|d| d.asset_class == Ribbon).unwrap();
    let mut ribbon = engine::DecorationState::new(r.clone());
    ribbon.visible = true;
    let f = deco::frame(&ribbon, [64., 16.], 0., 1.).unwrap();
    assert_eq!(f.color[..3], [17./255.,34./255.,51./255.]);
    assert!((f.color[3] - 0.16 * 128./255.).abs() < 0.0001);
    let wipe = c.decorations.iter().find(|d| d.id == "2als6hy").unwrap();
    assert_eq!(wipe.tint, Some(chart::parse_hex_color("C9264DFF", &[])));
}

#[test]
fn still_shining_starts_without_titles_or_lyrics_and_can_resume() {
    let path = std::path::Path::new("maps/still-shining/chart.json");
    let c = chart::load_chart(CHART_BYTES).unwrap();
    let mut track = tech::Track::read(path, c.hide_jizura_text);
    assert!(c.jizura_lyrics && track.hide_lyrics && !track.hide_deco);
    assert!(!track.hide_text_at(c.jizura_lyrics, 1.));
    let cues = &track.native.as_ref().unwrap().cues;
    assert_eq!(cues.len(), 3);
    for cue in cues {
        assert!(track.hide_text_at(c.jizura_lyrics, (cue.start + cue.end) * 0.5));
    }
    assert!(track.hide_text_at(c.jizura_lyrics, 27.01));
    track.hide_lyrics = false;
    assert!(!track.hide_text_at(c.jizura_lyrics, 27.01));
    let other = chart::load_chart(include_bytes!("../../maps/first-dance/chart.json")).unwrap();
    assert!(!other.hide_jizura_text);
}
