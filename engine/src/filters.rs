// BGRA input. Preserve WinForms transparency key (R=1,G=2,B=3).
#[no_mangle]
pub unsafe extern "C" fn filter(
    ptr: *mut u32,
    w: i32,
    h: i32,
    t: f64,
    params: *const f64,
    key: u32,
) {
    if w <= 0 || h <= 0 || w > 16384 || h > 16384 || ptr.is_null() || params.is_null() {
        return;
    }
    let dst = std::slice::from_raw_parts_mut(ptr, (w * h) as usize);
    let f = std::slice::from_raw_parts(params, 12);
    process(dst, w, h, t, f, key)
}
fn process(dst: &mut [u32], w: i32, h: i32, t: f64, f: &[f64], key: u32) {
    let src = dst.to_vec();
    let sample = |x: i32, y: i32| src[(x.clamp(0, w - 1) + y.clamp(0, h - 1) * w) as usize];
    let shift = (f[0] * w as f64 / 16000.).round() as i32;
    let cell = 1 + (f[1].abs() * w as f64 / 18000.) as i32;
    let blur = (f[6].abs() * w as f64 / 6000.).round() as i32;
    let gain = 1. + f[9] as f32 / 100.;
    let mut seed = (t * 24.) as u32 | 1;
    for y in 0..h {
        let wave = ((y as f64 / h as f64 * 31. + t * 5.).sin() * f[2] * w as f64 / 18000.) as i32;
        let dy = y as f32 * 2. / h as f32 - 1.;
        for x in 0..w {
            let u = x / cell * cell + wave;
            let v = y / cell * cell;
            let pixel = sample(u, v);
            if pixel == key {
                dst[(y * w + x) as usize] = key;
                continue;
            }
            let dx = x as f32 * 2. / w as f32 - 1.;
            let mut b = (pixel & 255) as f32;
            let mut g = ((pixel >> 8) & 255) as f32;
            let mut r = ((pixel >> 16) & 255) as f32;
            if shift != 0 {
                b = (sample(u + shift, v) & 255) as f32;
                r = ((sample(u - shift, v) >> 16) & 255) as f32
            }
            if blur > 0 || f[7] != 0. {
                let rx = ((w / 2 - u) as f64 * f[7] / 2400.) as i32;
                let ry = ((h / 2 - v) as f64 * f[7] / 2400.) as i32;
                for c in [
                    sample(u - blur + rx, v + ry),
                    sample(u + blur + rx, v + ry),
                    sample(u + 2 * rx, v - blur + 2 * ry),
                    sample(u + 2 * rx, v + blur + 2 * ry),
                ] {
                    b += (c & 255) as f32;
                    g += ((c >> 8) & 255) as f32;
                    r += ((c >> 16) & 255) as f32;
                }
                b /= 5.;
                g /= 5.;
                r /= 5.;
            }
            if f[3] > 0. {
                let l = r * 0.299 + g * 0.587 + b * 0.114;
                r = l;
                g = l;
                b = l
            }
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((seed >> 24) as f32 - 128.) * (f[4] + f[8] * 0.5) as f32 / 750.;
            let shade = (1. - (dx * dx + dy * dy) * f[5] as f32 / 260.).max(0.);
            let conv = |c: f32| {
                let d = ((c - 128.) * gain + 128.) * shade + noise;
                let d = if f[10] > 0. { 255. - d } else { d };
                d.clamp(0., 255.) as u32
            };
            dst[(y * w + x) as usize] = 0xff000000 | (conv(r) << 16) | (conv(g) << 8) | conv(b);
        }
    }
}
#[test]
fn preserve_key() {
    let mut p = [0xff010203, 0xff123456];
    let mut f = [0.; 12];
    f[10] = 1.;
    process(&mut p, 2, 1, 0., &f, 0xff010203);
    assert_eq!(p, [0xff010203, 0xffedcba9])
}
#[test]
fn neutral() {
    let mut p = [0xffabcdef, 0xff432109];
    let q = p;
    process(&mut p, 2, 1, 0., &[0.; 12], 0);
    assert_eq!(p, q)
}
