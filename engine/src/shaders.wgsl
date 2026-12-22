// Window Dance rendering and VFX (pure Rust + wgpu).

// ---------- SPRITE / QUAD / FLASH ----------
struct SpriteUniform {
    // xy = center in 352x198 space (top-down), zw = size in 352x198 space
    rect: vec4<f32>,
    // x = sprite angle rad, y = cam zoom, z = cam angle rad, w = solid flag (1.0 = ignore tex)
    params: vec4<f32>,
    // xy = cam pos (0..100), zw = room size (352, 198)
    cam: vec4<f32>,
    color: vec4<f32>,
};

@group(0) @binding(0) var<uniform> spr: SpriteUniform;
@group(0) @binding(1) var spr_tex: texture_2d<f32>;
@group(0) @binding(2) var spr_samp: sampler;

struct QuadOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_sprite(@builtin(vertex_index) vid: u32) -> QuadOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-0.5, -0.5),
        vec2<f32>( 0.5, -0.5),
        vec2<f32>(-0.5,  0.5),
        vec2<f32>(-0.5,  0.5),
        vec2<f32>( 0.5, -0.5),
        vec2<f32>( 0.5,  0.5),
    );
    let c = corners[vid];
    let uv = c + vec2<f32>(0.5, 0.5);

    // Local pixel position relative to sprite center
    let local_p = c * spr.rect.zw;
    let sa = cos(spr.params.x);
    let sb = sin(spr.params.x);
    // RD positive angle = CCW in Y-up -> CCW in Y-down is negative angle
    let rot_p = vec2<f32>(
        local_p.x * sa + local_p.y * sb,
        -local_p.x * sb + local_p.y * sa
    );
    var world_p = spr.rect.xy + rot_p;

    // Apply room camera transform (skipped for fullscreen overlays when params.w >= 1.5)
    let room_sz = spr.cam.zw;
    if (spr.params.w >= 0.0 && spr.params.w < 1.5) {
        let cam_center = vec2<f32>(
            spr.cam.x * 0.01 * room_sz.x,
            (1.0 - spr.cam.y * 0.01) * room_sz.y
        );
        var rel = world_p - cam_center;
        let ca = cos(spr.params.z);
        let cb = sin(spr.params.z);
        rel = vec2<f32>(rel.x * ca + rel.y * cb, -rel.x * cb + rel.y * ca);
        world_p = rel * spr.params.y + room_sz * 0.5;
    }

    let ndc_x = (world_p.x / room_sz.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (world_p.y / room_sz.y) * 2.0;

    var o: QuadOut;
    o.pos = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    o.uv = uv;
    return o;
}

// Glyph mask effects driven by song position, independent of presentation rate.
// params.yz = local progress, song beats. cam.xy = chroma, motion.
// color.rgb = accent, color.a = bloom strength.
fn native_text(uv: vec2<f32>) -> vec4<f32> {
    let kind = i32(spr.params.w) - 3;
    let p = spr.params.y;
    let beat = spr.params.z;
    let m = spr.cam.y;
    let px = 1.0 / spr.cam.zw * 0.5;
    let band = floor(uv.y*30.0);
    let side = select(-1.0, 1.0, uv.x >= 0.5);
    let row = hash11(band)*2.0-1.0;
    let arrive = 1.0-smoothstep(0.0,0.86,p);
    let leave = smoothstep(0.08,1.0,p);
    var q = uv;
    var alpha = 1.0;
    var shine = 0.0;
    var split = 0.0;
    switch kind {
        case 1: {
            let cell = floor(uv * vec2<f32>(16.0,8.0));
            q += (hash22(cell)-0.5)*arrive*arrive*0.48*m;
            alpha = smoothstep(0.0,0.34,p);
        }
        case 2: { shine = 1.0-smoothstep(0.0,0.12,abs(uv.x+uv.y*0.22-1.4*p)); }
        case 3: { q.x -= side*leave*leave*0.52*m; alpha=1.0-leave; }
        case 4: { shine = 0.7 + 0.3*cos(beat*6.283185); }
        case 5: { q.y += 0.038*m*sin(uv.x*19.0-beat*3.14159); }
        case 6: { q.x += row*arrive*0.5*m; alpha=smoothstep(0.0,0.22,p); split=arrive; }
        case 7: { q=(uv-0.5)/(1.0+0.12*m*exp(-6.0*fract(beat)))+0.5; }
        case 8: { alpha=smoothstep(leave-0.09,leave+0.09,hash21(floor(uv/px/3.0)))*(1.0-smoothstep(0.85,1.0,p)); }
        case 9: { q.x -= side*arrive*arrive*m*0.44; alpha=smoothstep(0.0,0.42,p); }
        case 10: { q=(uv-0.5)/(1.0+0.065*m*sin(p*3.14159))+0.5; }
        case 11: { q.x += row*leave*m*0.48; alpha=1.0-leave; split=leave; }
        case 13: { split=sin(p*3.14159); }
        case 14: { q=(uv-0.5)/(1.0+m*0.22*smoothstep(0.0,1.0,p))+0.5; }
        case 15: { q += vec2<f32>(cos(p*6.283185),sin(p*6.283185))*m*0.04; }
        default: {}
    }
    let mask = textureSampleLevel(spr_tex,spr_samp,q,0.0);
    let ink = mask.a;
    if (kind == 16) {
        // Highlight the newest syllable without moving a split-window crop.
        let attack = exp(-5.0*p);
        let sweep = 1.0-smoothstep(0.0,0.15,abs(uv.x-fract(beat*0.25)));
        shine = 0.32 + mask.r*(0.30+0.32*attack) + sweep*0.16*m;
    }
    var halo = 0.0;
    if (spr.color.a > 0.0) {
        for (var i=0; i<8; i++) {
            let theta = f32(i)*0.785398;
            let step_uv = vec2<f32>(cos(theta),sin(theta))*px;
            halo += textureSampleLevel(spr_tex,spr_samp,q+step_uv*2.0,0.0).a*0.09;
            halo += textureSampleLevel(spr_tex,spr_samp,q+step_uv*6.0,0.0).a*0.035;
        }
    }
    let shift = vec2<f32>(px.x*spr.cam.x*split,0.0);
    let ghost = textureSampleLevel(spr_tex,spr_samp,q+shift,0.0).a*split;
    let glow = halo*spr.color.a*(0.44+shine);
    var rgb = mix(spr.color.rgb,vec3<f32>(1.0),ink*(0.34+0.66*shine));
    if (kind == 16) {
        let active_ink = mix(spr.color.rgb, vec3<f32>(1.0),0.16+0.3*exp(-5.0*p));
        rgb = mix(spr.color.rgb, mix(vec3<f32>(0.92,0.96,1.0),active_ink,mask.r),smoothstep(0.0,0.55,ink));
    }
    return vec4<f32>(mix(rgb,vec3<f32>(0.72,0.48,1.0),ghost*(1.0-ink)),clamp(max(ink,max(glow,ghost*0.65))*alpha,0.0,1.0));
}

@fragment
fn fs_sprite(in: QuadOut) -> @location(0) vec4<f32> {
    if (spr.params.w >= 3.0) { return native_text(in.uv); }
    if (spr.params.w > 0.5 && spr.params.w < 1.5) {
        return spr.color;
    }
    // Negative modes carry repeat in params.yz and scroll in cam.xy.
    if (spr.params.w < 0.0) {
        let coord = in.uv * spr.params.yz + spr.cam.xy;
        var uv = fract(coord);
        if (spr.params.w < -2.5) {
            let coverage = textureSampleLevel(spr_tex, spr_samp, uv, 0.0).a;
            return vec4<f32>(spr.color.rgb, spr.color.a * coverage);
        }
        if (spr.params.w < -1.5) {
            uv.x = 1.0 - abs(2.0 * fract(coord.x * 0.5) - 1.0);
        }
        return textureSampleLevel(spr_tex, spr_samp, uv, 0.0) * spr.color;
    }
    let tex_c = textureSample(spr_tex, spr_samp, in.uv);
    return tex_c * spr.color;
}

// ---------- FULLSCREEN TRIANGLE HELPER ----------
@vertex
fn vs_full(@builtin(vertex_index) vid: u32) -> QuadOut {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    let p = pos[vid];
    var o: QuadOut;
    o.pos = vec4<f32>(p, 0.0, 1.0);
    o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return o;
}

// ---------- VFX UNIFORMS (ALL 40 PRESETS) ----------
struct Vfx {
    time_and_beat: vec4<f32>, // time, beat, shake_x, shake_y
    p0: vec4<f32>,            // aberration, mosaic, screen_waves, bw
    p1: vec4<f32>,            // noise, vignette, blur, radial_blur
    p2: vec4<f32>,            // rad_pos_x, rad_pos_y, grain, contrast
    p3: vec4<f32>,            // saturation, hue_shift, invert, flip_x
    p4: vec4<f32>,            // flip_y, jpeg, fisheye, wavy_rows
    p5: vec4<f32>,            // wavy_speed, heat_dist, heat_x, heat_y
    p6: vec4<f32>,            // bloom, bloom_thresh, blue_bloom, vhs
    p7: vec4<f32>,            // vhs_rewind, glitch_obs, shatter_val, shatter_age
    p8: vec4<f32>,            // hall_mirrors, scroll_x, scroll_y, bass_pulse
    p9: vec4<f32>,            // rain, snow, blizzard, embers
    p10: vec4<f32>,           // diamonds, confetti, burst_t, matrix
    p11: vec4<f32>,           // eyes_small, funk, numbers_above, scroll_active
    bloom_color: vec4<f32>,
    embers_color: vec4<f32>,
    diamonds_color: vec4<f32>,
    eyes_color: vec4<f32>,
    backdrop_fx: vec4<f32>,
};

@group(0) @binding(0) var<uniform> vfx: Vfx;
@group(0) @binding(1) var vfx_tex: texture_2d<f32>;
@group(0) @binding(2) var vfx_samp: sampler;

fn hash21(p_in: vec2<f32>) -> f32 {
    var p = fract(p_in * vec2<f32>(123.34, 456.21));
    p = p + dot(p, p + 45.32);
    return fract(p.x * p.y);
}

fn hash11(x: f32) -> f32 {
    return fract(sin(x * 127.1 + 311.7) * 43758.5453123);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    let n = sin(vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3))));
    return fract(n * 43758.5453);
}

fn hue_rotate(col: vec3<f32>, angle: f32) -> vec3<f32> {
    let k = vec3<f32>(0.57735, 0.57735, 0.57735);
    let c = cos(angle);
    return col * c + cross(k, col) * sin(angle) + k * dot(k, col) * (1.0 - c);
}

fn sample_safe(uv: vec2<f32>) -> vec4<f32> {
    if (vfx.p11.w > 0.5) {
        return textureSampleLevel(vfx_tex, vfx_samp, fract(uv), 0.0);
    }
    return textureSampleLevel(vfx_tex, vfx_samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
}

// PASS 1: Geometry, Distortion, Scroll, Flip, Mosaic, VHS, JPEG, GlassShatter, BassDrop
@fragment
fn fs_vfx_geom(in: QuadOut) -> @location(0) vec4<f32> {
    let t = vfx.time_and_beat.x;
    var uv = in.uv;

    // FlipScreen
    if (vfx.p3.w > 0.5) { uv.x = 1.0 - uv.x; }
    if (vfx.p4.x > 0.5) { uv.y = 1.0 - uv.y; }

    // Camera Shake (ShakeOnHeartBeat / ShakeOnHit)
    uv = uv + vfx.time_and_beat.zw;

    // CustomScreenScroll
    if (vfx.p11.w > 0.5) {
        uv = fract(uv + vec2<f32>(vfx.p8.y, -vfx.p8.z));
    }

    // BassDropOnHit radial shockwave distortion
    let bass = vfx.p8.w;
    if (bass > 0.001) {
        let d_vec = uv - vec2<f32>(0.5, 0.5);
        let dist = length(d_vec * vec2<f32>(1.7777, 1.0));
        let wave_pos = (1.0 - bass) * 1.1;
        let ring = exp(-pow((dist - wave_pos) * 14.0, 2.0)) * bass;
        if (dist > 0.0001) {
            uv = uv - normalize(d_vec) * ring * 0.045;
        }
        // Punch zoom
        uv = (uv - 0.5) * (1.0 - bass * 0.045) + 0.5;
    }

    // Fisheye distortion
    let fish = vfx.p4.z;
    if (abs(fish) > 0.01) {
        let c = uv - vec2<f32>(0.5, 0.5);
        let r2 = dot(c, c);
        let k = fish * 0.022;
        uv = vec2<f32>(0.5, 0.5) + c * (1.0 + k * r2 * 2.0);
    }

    // ScreenWaves
    let waves = vfx.p0.z;
    if (abs(waves) > 0.01) {
        let amp = waves * 0.00018;
        uv.x = uv.x + sin(uv.y * 28.0 + t * 7.0) * amp;
        uv.y = uv.y + cos(uv.x * 20.0 + t * 5.0) * amp * 0.35;
    }

    // WavyRows
    let wavy = vfx.p4.w;
    if (abs(wavy) > 0.01) {
        let spd = max(vfx.p5.x, 0.05);
        let row = floor(uv.y * 99.0);
        uv.x = uv.x + sin(row * 0.35 + t * 6.0 * spd) * (wavy * 0.00038);
    }

    // HeatDistortion
    let heat = vfx.p5.y;
    if (abs(heat) > 0.01) {
        let hc = vec2<f32>(vfx.p5.z, vfx.p5.w);
        let falloff = clamp(1.0 - length(uv - hc) * 0.9, 0.15, 1.0);
        let strength = clamp(heat * 0.00012, -0.05, 0.05) * falloff;
        uv.x = uv.x + sin(uv.y * 42.0 - t * 11.0 + uv.x * 9.0) * strength;
        uv.y = uv.y + cos(uv.x * 36.0 - t * 9.0) * strength * 0.6;
    }

    // VHS & VHSRewind horizontal tracking wobble & tears
    let vhs = vfx.p6.w;
    let rew = vfx.p7.x * 0.01;
    var vhs_flash = 0.0;
    if (vhs > 0.01 || abs(rew) > 0.01) {
        let amt = max(vhs, abs(rew));
        let band = floor(uv.y * 36.0);
        let j = (hash21(vec2<f32>(band, floor(t * 24.0))) - 0.5) * 0.008 * amt;
        uv.x = uv.x + j;
        if (abs(rew) > 0.01) {
            let bar_y = fract(t * 2.1 + hash11(floor(t * 15.0)) * 0.5);
            let bar = smoothstep(0.05, 0.0, abs(uv.y - bar_y));
            uv.x = uv.x + bar * 0.06 * rew;
            vhs_flash = bar * 0.55 * min(abs(rew), 1.5);
        }
    }

    // Mosaic / Pixelate
    let mos = vfx.p0.y;
    if (abs(mos) > 0.5) {
        let blocks = clamp(352.0 / (1.0 + abs(mos) * 0.045), 16.0, 352.0);
        let grid = vec2<f32>(blocks, blocks * (198.0 / 352.0));
        uv = (floor(uv * grid) + vec2<f32>(0.5, 0.5)) / grid;
    }

    // JPEG block quantization UV snap
    let jpeg = vfx.p4.y;
    if (abs(jpeg) > 0.5) {
        let q = clamp(abs(jpeg) * 0.01, 0.0, 5.0);
        let bsize = max(1.0, floor(2.0 + q * 3.0));
        let res = vec2<f32>(352.0, 198.0) / bsize;
        let blk_uv = (floor(uv * res) + vec2<f32>(0.5, 0.5)) / res;
        uv = mix(uv, blk_uv, clamp(q * 0.25, 0.0, 0.65));
    }

    // GlassShatter Voronoi shards
    let shatter = vfx.p7.z;
    var crack_glow = 0.0;
    if (shatter > 0.01) {
        let s_age = vfx.p7.w;
        let p = (uv - 0.5) * vec2<f32>(1.7777, 1.0) * 5.0;
        let ip = floor(p);
        let fp = fract(p);
        var min_d = 10.0;
        var second_d = 10.0;
        var cell_id = vec2<f32>(0.0);
        for (var oy: i32 = -1; oy <= 1; oy = oy + 1) {
            for (var ox: i32 = -1; ox <= 1; ox = ox + 1) {
                let nb = vec2<f32>(f32(ox), f32(oy));
                let pt = nb + hash22(ip + nb) * 0.8 + vec2<f32>(0.1);
                let d = length(pt - fp);
                if (d < min_d) {
                    second_d = min_d;
                    min_d = d;
                    cell_id = ip + nb;
                } else if (d < second_d) {
                    second_d = d;
                }
            }
        }
        let edge = second_d - min_d;
        crack_glow = smoothstep(0.08, 0.0, edge) * shatter;
        let rnd = hash22(cell_id) - vec2<f32>(0.5);
        let drop = min(s_age * 0.12, 0.45) * hash21(cell_id + 3.0);
        uv = uv + rnd * 0.035 * shatter + vec2<f32>(0.0, drop * 0.06 * shatter);
    }

    // Base sample + HallOfMirrors recursive reflection
    var col = sample_safe(uv);
    if (vfx.p8.x > 0.5) {
        let m1 = sample_safe((uv - 0.5) * 1.18 + 0.5);
        let m2 = sample_safe((uv - 0.5) * 1.42 + 0.5);
        let edge_mask = smoothstep(0.32, 0.48, max(abs(uv.x - 0.5), abs(uv.y - 0.5)));
        let m_col = m1 * 0.85 + m2 * 0.15;
        col = mix(col, m_col, edge_mask * 0.72);
    }

    // JPEG posterization & chroma artifact
    if (abs(jpeg) > 0.5) {
        let q = clamp(abs(jpeg) * 0.01, 0.0, 5.0);
        let levels = max(3.0, 28.0 - q * 5.0);
        let lum = dot(col.rgb, vec3<f32>(0.299, 0.587, 0.114));
        let quant_rgb = floor(col.rgb * levels + 0.5) / levels;
        let chroma = sample_safe(uv + vec2<f32>(0.004 * q, 0.0)).rgb - vec3<f32>(lum);
        let dirty = quant_rgb + chroma * (0.18 * clamp(q, 0.0, 2.0));
        col = vec4<f32>(mix(col.rgb, dirty, clamp(q * 0.35, 0.0, 0.92)), col.a);
    }

    let geom_fx = vec3<f32>(vhs_flash + crack_glow * 0.85) * col.a;
    let geom_fx_a = max(geom_fx.r, max(geom_fx.g, geom_fx.b));
    let geom_a = clamp(max(col.a, geom_fx_a), 0.0, 1.0);
    col = vec4<f32>(
        clamp(col.rgb + geom_fx, vec3<f32>(0.0), vec3<f32>(geom_a)),
        geom_a
    );
    return col;
}

// PASS 2: Aberration, Blur, RadialBlur, Bloom, BlueBloom, Color grading, Grain/Noise,
//         Vignette/Flicker, Matrix, Rain, Snow, Blizzard, Embers, Diamonds, Confetti, Eyes, Funk
// Procedural backdrop assets. All layers return premultiplied color.
fn petals(uv: vec2<f32>, t: f32, scale: f32, seed: f32) -> vec4<f32> {
    let grid = uv * vec2<f32>(1.77778, 1.0) * scale
        - vec2<f32>(0.23 * t + 0.12 * sin(t + seed), 0.39 * t + seed);
    let id = floor(grid);
    let n = hash21(id);
    let m = hash21(id + 11.7);
    let angle = t * (0.6 + m) + n * 6.28;
    let offset = vec2<f32>(0.16 * sin(angle) + 0.25 * (m - 0.5), 0.48 * (n - 0.5));
    let d = fract(grid) - 0.5 - offset;
    let axis = vec2<f32>(cos(angle), sin(angle));
    let q = vec2<f32>(dot(d, axis) / (0.5 + 0.5 * abs(cos(angle * 1.3))),
        dot(d, vec2<f32>(-axis.y, axis.x))) / (0.065 + 0.065 * m);
    let shape = length(vec2<f32>(q.x * (1.45 + 0.45 * q.y), q.y))
        + 0.29 * max(0.0, -q.y - abs(q.x) * 3.0);
    let a = (1.0 - smoothstep(0.83, 1.08, shape)) * (0.38 + 0.52 * n);
    let col = mix(vec3<f32>(1.0, 0.29, 0.55), vec3<f32>(1.0, 0.93, 0.85),
        clamp(0.55 - 0.45 * q.y + 0.22 * q.x, 0.0, 1.0));
    return vec4<f32>(col * a, a);
}

fn backdrop_art(uv: vec2<f32>, t: f32, beat: f32, mode: f32) -> vec4<f32> {
    let pulse = 0.5 + 0.5 * cos(beat * 6.283185);
    if (mode > 1.5 && mode < 2.5) {
        let near_layer = petals(uv, t, 6.0, 4.1);
        return near_layer + (1.0 - near_layer.a) * 0.56 * petals(uv, t * 0.8, 10.0, 1.5);
    }
    let p = (uv - 0.5) * vec2<f32>(1.77778, 1.0);
    let cyan = vec3<f32>(0.15, 1.0, 0.91);
    let violet = vec3<f32>(0.72, 0.36, 1.0);
    if (mode > 2.5) {
        let theta = t * 0.22;
        let axis = vec2<f32>(cos(theta), sin(theta));
        let q = vec2<f32>(dot(p, axis), dot(p, vec2<f32>(-axis.y, axis.x)) * 1.5);
        let r = length(q);
        let ray = q / max(0.001, r);
        let d = abs(r - 0.72 - 0.025 * sin(6.0 * ray.y + t) - 0.008 * pulse);
        let head = max(0.0, dot(ray, vec2<f32>(cos(t), sin(t))));
        let hot = pow(head, 64.0);
        let a = (0.4 + 0.55 * hot) * (1.0 - smoothstep(0.001, 0.006 + 0.008 * hot, d))
            + (0.11 + 0.2 * hot) * exp(-60.0 * d);
        let col = mix(mix(cyan, violet, 0.5 + 0.5 * ray.x), vec3<f32>(1.0), hot);
        return vec4<f32>(col, 1.0) * min(1.0, a);
    }
    let wave = sin(uv.x * 6.0 + t * 0.55) + 0.4 * sin(uv.x * 13.0 - t * 0.32);
    let band = abs(p.y - 0.08 * wave) - 0.41;
    let folds = 0.76 + 0.24 * sin(uv.x * 97.0 + 6.0 * wave);
    let glow = exp(-abs(band) * 14.0) * folds * (0.46 + 0.08 * pulse);
    let hue = 0.5 + 0.5 * sin(uv.x * 5.0 + t * 0.34 + p.y * 3.0);
    let grid = p * 11.0 + vec2<f32>(0.0, t * 0.09);
    let n = hash21(floor(grid));
    let d = abs(fract(grid) - 0.25 - 0.5 * vec2<f32>(n, hash21(floor(grid) + 4.0)));
    let sparkle = (1.0 - smoothstep(0.01, 0.045, min(d.x, d.y) + 0.29 * max(d.x, d.y)))
        * (0.5 + 0.38 * sin(2.1 * t + 45.0 * n)) * step(0.66, n);
    return vec4<f32>(vec3<f32>(sparkle), sparkle) +
        vec4<f32>(mix(cyan, violet, hue), 1.0) * glow * (1.0 - sparkle);
}

// Premultiplied chart art, behind the current room. One sample per cell,
// no particle buffers or frame-to-frame state.
fn ink(col: vec3<f32>, opacity: f32) -> vec4<f32> {
    let a = clamp(opacity, 0.0, 1.0);
    return vec4<f32>(col * a, a);
}

fn chart_art(uv: vec2<f32>, t: f32, beat: f32) -> vec4<f32> {
    let p = uv * vec2<f32>(352.0, 198.0);
    var art = vec4<f32>(0.0);
    if (vfx.p10.w > 0.5) {
        let x = floor(p.x / 12.0);
        let seed = hash11(x);
        let y = p.y / 12.0 - t * (2.0 + seed * 2.0);
        let trail = fract(floor(y) / 11.0 + seed);
        let q = vec2<f32>(fract(p.x / 12.0), fract(y)) - 0.5;
        let zero = abs(length(q * vec2<f32>(1.5, 1.0)) - 0.26);
        let one = max(abs(q.x), abs(q.y) - 0.22);
        let digit = select(zero, one, hash21(vec2<f32>(x, floor(y))) > 0.5);
        art += ink(vec3<f32>(0.27, 0.96, 0.60), (1.0 - smoothstep(0.025, 0.09, digit)) * trail * trail * 0.28);
    }
    if (vfx.p9.w > 0.01 || vfx.p10.x > 0.01) {
        let g = (p + vec2<f32>(sin(t) * 5.0, t * 18.0)) / 24.0;
        let r = hash22(floor(g));
        let q = abs(fract(g) - 0.2 - r * 0.6);
        let glow = 1.0 - smoothstep(0.0, 0.11, length(q));
        let gem = 1.0 - smoothstep(0.012, 0.057, abs(q.x + q.y - 0.14));
        art += ink(vfx.embers_color.rgb, glow * vfx.p9.w * 0.006 * vfx.embers_color.a);
        art += ink(vfx.diamonds_color.rgb, gem * step(0.72, r.x) * vfx.p10.x * 0.004 * vfx.diamonds_color.a);
    }
    if (vfx.p9.y > 0.01 || vfx.p9.z > 0.01) {
        let wind = min(vfx.p9.z * 0.01, 2.0);
        let g = (p - vec2<f32>(sin(t) * 6.0 + wind * 39.0 * t, (16.0 + wind * 21.0) * t)) / 17.0;
        let r = hash22(floor(g));
        let q = fract(g) - 0.15 - 0.7 * r;
        let flake = 1.0 - smoothstep(0.015, 0.048 + 0.05 * r.x, length(q));
        art += ink(vec3<f32>(0.85, 0.93, 1.0), flake * min(0.75, (vfx.p9.y + vfx.p9.z) * 0.004));
    }
    if (vfx.p10.y > 0.0 || vfx.p10.z >= 0.0) {
        let age = max(0.0, vfx.p10.z);
        let burst = select(0.0, 1.0 - smoothstep(1.0, 4.5, age), vfx.p10.z >= 0.0);
        let zoom = select(1.0, 0.15 + age * 0.72, burst > 0.0);
        let g = (p - vec2<f32>(176.0, 99.0) - vec2<f32>(sin(t * 2.0) * 8.0, 42.0 * t)) / 23.0;
        let b = (p - vec2<f32>(176.0, 120.0 - age * 80.0 + age * age * 33.0)) / (23.0 * zoom);
        for (var i = 0; i < 2; i++) {
            let cell = select(g, b, i == 1);
            let r = hash22(floor(cell));
            let q = fract(cell) - 0.2 - r * 0.6;
            let axis = vec2<f32>(cos(t * 4.0 + r.x * 6.28), sin(t * 4.0 + r.x * 6.28));
            let d = max(abs(dot(q, axis)) * 0.5, abs(dot(q, vec2<f32>(axis.y, -axis.x))));
            let col = 0.65 + 0.35 * cos(vec3<f32>(0.0, 2.1, 4.2) + r.y * 6.28);
            let power = select(vfx.p10.y * 0.46, burst * (1.0 - smoothstep(3.0, 5.0, length(b))), i == 1);
            art += ink(col, power * (1.0 - smoothstep(0.04, 0.075, d)));
        }
    }
    if (vfx.p11.x > 0.01) {
        let q = fract((p - vfx.backdrop_fx.yz * t * 0.3) / vec2<f32>(54.0, 36.0)) - 0.5;
        let lid = abs(q.y) + 1.8 * q.x * q.x;
        let eye = (1.0 - smoothstep(0.10, 0.13, lid)) * smoothstep(0.04, 0.065, length(q));
        art += ink(vfx.eyes_color.rgb, eye * 0.003 * vfx.p11.x * vfx.eyes_color.a);
    }
    if (vfx.p11.z > 0.5) {
        // Count the eight beats in Still Shining using 3x5 digit masks.
        let digits = array<u32, 8>(11415u, 29671u, 29647u, 23497u, 31183u, 31215u, 29257u, 31727u);
        let q = vec2<f32>(fract(uv.x * 4.0) * 88.0 - 41.0, p.y - 38.0 + fract(beat) * 8.0) * 0.5;
        if (all(q >= vec2<f32>(0.0)) && all(q < vec2<f32>(3.0, 5.0))) {
            let bit = 14u - u32(q.y) * 3u - u32(q.x);
            let on = (digits[u32(beat) % 8u] >> bit) & 1u;
            art += ink(vec3<f32>(0.93, 0.84, 1.0), f32(on) * (1.0 - fract(beat)) * 0.52);
        }
    }
    return min(art, vec4<f32>(1.0));
}

@fragment
fn fs_vfx_post(in: QuadOut) -> @location(0) vec4<f32> {
    let t = vfx.time_and_beat.x;
    let beat = vfx.time_and_beat.y;
    let uv = in.uv;
    let texel = vec2<f32>(1.0 / 704.0, 1.0 / 396.0);

    var base = textureSampleLevel(vfx_tex, vfx_samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
    var rgb = base.rgb;
    var out_a = base.a;

    // Aberration (horizontal RGB split, also propagates alpha fringe)
    let ab = vfx.p0.x;
    if (abs(ab) > 0.1) {
        let shift = ab * 0.000045;
        let rs = textureSampleLevel(vfx_tex, vfx_samp, clamp(uv - vec2<f32>(shift, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        let bs = textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + vec2<f32>(shift, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        rgb = vec3<f32>(rs.r, rgb.g, bs.b);
        out_a = max(out_a, max(rs.a, bs.a));
    }

    // Blur (9-tap smooth disc, including alpha feathering)
    let blur = vfx.p1.z;
    if (abs(blur) > 0.2) {
        let br = texel * clamp(abs(blur) * 0.14, 0.0, 14.0);
        var acc = vec4<f32>(rgb, out_a);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + vec2<f32>( br.x, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + vec2<f32>(-br.x, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + vec2<f32>(0.0,  br.y), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + vec2<f32>(0.0, -br.y), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + br * 0.7, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv - br * 0.7, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + vec2<f32>( br.x, -br.y) * 0.7, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        acc = acc + textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + vec2<f32>(-br.x,  br.y) * 0.7, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        rgb = acc.rgb / 9.0;
        out_a = acc.a / 9.0;
    }

    // RadialBlur (8-tap zoom blur centered at radial_blur_pos, including alpha)
    let rblur = vfx.p1.w;
    if (abs(rblur) > 0.2) {
        let rc = vfx.p2.xy;
        let dir = (rc - uv) * clamp(rblur * 0.00055, -0.04, 0.04);
        var acc = vec4<f32>(rgb, out_a);
        for (var i: i32 = 1; i <= 7; i = i + 1) {
            let suv = clamp(uv + dir * f32(i), vec2<f32>(0.0), vec2<f32>(1.0));
            acc = acc + textureSampleLevel(vfx_tex, vfx_samp, suv, 0.0);
        }
        rgb = acc.rgb / 8.0;
        out_a = acc.a / 8.0;
    }

    // Bloom & BlueBloom (halo extends cleanly into alpha channel)
    let bloom = vfx.p6.x;
    let bbloom = vfx.p6.z;
    if (bloom > 0.05 || bbloom > 0.05) {
        let thresh = select(vfx.p6.y, 0.14, bbloom > bloom * 0.2);
        let amt = select(bloom * 0.035, 0.55, bbloom > bloom * 0.2);
        let tint = select(vfx.bloom_color.rgb, vec3<f32>(0.35, 0.65, 1.0), bbloom > bloom * 0.2);
        var glow = vec3<f32>(0.0);
        let offs = array<vec2<f32>, 8>(
            vec2<f32>( 3.0,  0.0), vec2<f32>(-3.0,  0.0),
            vec2<f32>( 0.0,  3.0), vec2<f32>( 0.0, -3.0),
            vec2<f32>( 6.0,  6.0), vec2<f32>(-6.0,  6.0),
            vec2<f32>( 6.0, -6.0), vec2<f32>(-6.0, -6.0),
        );
        for (var i: i32 = 0; i < 8; i = i + 1) {
            let sc = textureSampleLevel(vfx_tex, vfx_samp, clamp(uv + offs[i] * texel * 1.5, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb;
            let lum = dot(sc, vec3<f32>(0.299, 0.587, 0.114));
            let mask = max(lum - thresh, 0.0);
            glow = glow + sc * mask;
        }
        let add_g = (glow / 8.0) * tint * amt * 2.2;
        rgb = rgb + add_g;
        out_a = max(out_a, max(add_g.r, max(add_g.g, add_g.b)));
    }

    // BlackAndWhite
    let bw = vfx.p0.w;
    if (bw > 0.001) {
        let l = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
        rgb = mix(rgb, vec3<f32>(l), clamp(bw, 0.0, 1.0));
    }

    // Saturation
    let sat = vfx.p3.x;
    if (abs(sat - 1.0) > 0.005) {
        let l = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
        rgb = mix(vec3<f32>(l), rgb, clamp(sat, 0.0, 4.0));
    }

    // Contrast
    let con = vfx.p2.w;
    if (abs(con - 1.0) > 0.005) {
        rgb = (rgb - vec3<f32>(0.5)) * con + vec3<f32>(0.5);
    }

    // HueShift
    let hue = vfx.p3.y;
    if (abs(hue) > 0.1) {
        rgb = hue_rotate(rgb, hue * 0.01 * 6.2831853);
    }

    // Funk (psychedelic beat wave)
    if (vfx.p11.y > 0.5) {
        let wave = vec3<f32>(
            0.5 + 0.5 * sin(beat * 3.14159 + uv.x * 4.0),
            0.5 + 0.5 * sin(beat * 3.14159 + uv.y * 4.0 + 2.094),
            0.5 + 0.5 * sin(beat * 3.14159 + (uv.x + uv.y) * 3.0 + 4.188)
        );
        rgb = mix(rgb, rgb * wave * 1.6 + wave * 0.18, 0.42);
    }

    // VHS scanline + subtle chroma warmth
    let vhs = vfx.p6.w;
    if (vhs > 0.01) {
        let scan = 0.88 + 0.12 * sin(uv.y * 396.0 * 3.14159);
        rgb = rgb * mix(1.0, scan, vhs * 0.7);
    }

    // Rain streaks
    let rain = vfx.p9.x;
    if (rain > 0.5) {
        let amt = clamp(rain * 0.01, 0.0, 3.0);
        let r_uv = vec2<f32>(uv.x * 55.0 + uv.y * 8.0, uv.y * 12.0 - t * 14.0);
        let cid = floor(r_uv);
        let f = fract(r_uv);
        let chance = hash21(cid);
        let streak = step(0.88 - min(amt * 0.08, 0.22), chance)
            * (1.0 - smoothstep(0.0, 0.12, abs(f.x - 0.5)))
            * smoothstep(0.0, 0.35, f.y)
            * (1.0 - f.y);
        let r_add = vec3<f32>(0.72, 0.85, 1.0) * streak * min(amt, 1.5) * 0.55;
        rgb = rgb + r_add;
        out_a = max(out_a, max(r_add.r, max(r_add.g, r_add.b)));
    }

    // Vignette & VignetteFlicker
    let vig = vfx.p1.y;
    if (vig > 0.005) {
        let d = (uv - vec2<f32>(0.5)) * 2.0;
        let falloff = clamp(1.0 - dot(d, d) * 0.42 * min(vig, 1.5), 0.0, 1.0);
        rgb = rgb * mix(1.0, falloff, clamp(vig, 0.0, 1.0));
    }

    // Noise (static) & Grain
    let noi = vfx.p1.x;
    let grn = vfx.p2.z;
    if (noi > 0.005 || abs(grn) > 0.5) {
        let rnd = hash21(floor(uv * vec2<f32>(352.0, 198.0)) + vec2<f32>(fract(t * 23.0) * 100.0, fract(t * 17.0) * 100.0)) - 0.5;
        let amp = noi * 0.24 + abs(grn) * 0.00055;
        rgb = rgb + vec3<f32>(rnd) * amp;
        out_a = max(out_a, abs(rnd) * amp * 0.65);
    }

    if (vfx.backdrop_fx.w > 0.5) {
        let deco = chart_art(uv, t, beat);
        rgb += deco.rgb * (1.0 - out_a);
        out_a += deco.a * (1.0 - out_a);
    }
    out_a = clamp(out_a, 0.0, 1.0);

    // InvertColors (invert premultiplied RGB within out_a so empty transparent areas stay transparent)
    if (vfx.p3.z > 0.5) {
        rgb = vec3<f32>(out_a) - rgb;
    }

    if (vfx.backdrop_fx.x > 0.5) {
        let art = backdrop_art(uv, t, beat, vfx.backdrop_fx.x);
        rgb += art.rgb * (1.0 - out_a);
        out_a += art.a * (1.0 - out_a);
    }
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(out_a)), out_a);
}

// Filter the completed room, including rain, captions and flashes.
@fragment
fn fs_glitch(in: QuadOut) -> @location(0) vec4<f32> {
    let t = vfx.time_and_beat.x;
    var uv = in.uv;
    // Hold the same torn rows across several frames while the read head slips.
    let glitch = clamp(vfx.p7.y, 0.0, 1.0);
    var split = 0.0;

    {
        let size = vec2<f32>(textureDimensions(vfx_tex));
        let px = floor(uv * size);
        let tick = floor(t * 30.0);
        let burst = floor(t * 7.0);
        let seed = hash21(vec2<f32>(burst, 4.3));
        let power = glitch * (0.45 + 0.55 * seed);
        let row = hash21(vec2<f32>(px.y, tick));
        // Vary packet height without breaking horizontal continuity.
        let group_id = floor(px.y / 12.0);
        let height = exp2(floor(hash21(vec2<f32>(group_id, burst + 1.7)) * 4.0));
        let band = group_id * 12.0 + floor((px.y - group_id * 12.0) / height);
        let packet = hash21(vec2<f32>(band, burst));
        let center = hash21(vec2<f32>(burst, 9.7));
        let dist = abs(fract(uv.y - center + 0.5) - 0.5);
        let tear = 1.0 - smoothstep(0.012, 0.035 + seed * 0.07, dist);
        let loss = max(tear, smoothstep(0.84, 0.98, packet));
        let direction = select(-1.0, 1.0, seed > 0.5);
        let slip = hash21(vec2<f32>(tick, burst));
        let offset = direction * (tear * (18.0 + 56.0 * slip)
            + loss * (packet - 0.5) * 45.0) + (row - 0.5) * loss * 9.0;
        uv.x += offset * power / size.x;
        split = direction * power * loss * (2.0 + 8.0 * slip) / size.x;

        // Repeat a short span of the damaged scanline, preserving its pixels.
        let width = 3.0 + floor(packet * 10.0);
        let x = uv.x * size.x;
        let repeat_x = floor(x / (width * 4.0)) * width * 4.0 + fract(x / width) * width;
        uv.x = mix(uv.x, repeat_x / size.x, loss * power);
    }
    let mid = sample_safe(uv);
    let left = sample_safe(uv - vec2<f32>(split, 0.0));
    let right = sample_safe(uv + vec2<f32>(split, 0.0));
    return vec4<f32>(left.r, mid.g, right.b, max(mid.a, max(left.a, right.a)));
}

// ---------- WINDOW COMPOSITE (SetWindowContent viewport camera) ----------
struct CompositeUniform {
    // xy = cam pos offset (-0.5..0.5), z = cam scale, w = cam angle rad
    cam: vec4<f32>,
    // x = transparent flag (1.0 = use RGB(1,2,3) color key), y = clear_only, zw = unused
    flags: vec4<f32>,
};

@group(0) @binding(0) var<uniform> comp: CompositeUniform;
@group(0) @binding(1) var comp_tex: texture_2d<f32>;
@group(0) @binding(2) var comp_samp: sampler;

@fragment
fn fs_composite(in: QuadOut) -> @location(0) vec4<f32> {
    let key = vec3<f32>(1.0 / 255.0, 2.0 / 255.0, 3.0 / 255.0);
    let is_trans = comp.flags.x > 0.5;
    let real_alpha = comp.flags.z > 0.5;
    let clear_col = select(
        vec4<f32>(0.0, 0.0, 0.0, 1.0),
        select(vec4<f32>(key, 1.0), vec4<f32>(0.0, 0.0, 0.0, 0.0), real_alpha),
        is_trans,
    );
    if (comp.flags.y > 0.5) {
        return clear_col;
    }

    var p = in.uv - vec2<f32>(0.5, 0.5);
    let ca = cos(comp.cam.w);
    let cb = sin(comp.cam.w);
    p = vec2<f32>(p.x * ca - p.y * cb, p.x * cb + p.y * ca);
    let s = max(comp.cam.z, 0.01);
    p = p / s;
    let suv = p + vec2<f32>(0.5 + comp.cam.x, 0.5 - comp.cam.y);

    if (suv.x < 0.0 || suv.x > 1.0 || suv.y < 0.0 || suv.y > 1.0) {
        return clear_col;
    }
    let c = textureSampleLevel(comp_tex, comp_samp, suv, 0.0);
    if (is_trans) {
        if (real_alpha) {
            // Room texture is already premultiplied; clamp RGB <= A for valid premultiplied alpha.
            return vec4<f32>(min(c.rgb, vec3<f32>(c.a)), c.a);
        }
        if (c.a < 0.05) {
            return vec4<f32>(key, 1.0);
        }
    }
    return vec4<f32>(c.rgb, 1.0);
}
