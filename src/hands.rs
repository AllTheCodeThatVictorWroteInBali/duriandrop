// The same pastel glove and curved sleeve are used for the portraits and live rig.
use super::*;
use ::image::imageops::{flip_horizontal, overlay};
fn shade(d: f32, light: f32) -> Rgba<u8> {
    let l = light.clamp(0., 1.);
    let rim = (d + 1.35).clamp(0., 1.);
    let c = [151. + 62. * l, 126. + 68. * l, 201. + 46. * l];
    let mut rgba = [0; 4];
    for i in 0..3 {
        rgba[i] = (c[i] * (1. - rim) + [63., 42., 101.][i] * rim) as u8
    }
    rgba[3] = ((0.4 - d).clamp(0., 1.) * 255.) as u8;
    Rgba(rgba)
}
// Every pose shares a palm origin. The rolled cuff is oriented by the arm,
// independently of the fingers, so a turning hand never exposes the sleeve end.
fn capsule(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    let axis = b - a;
    p.distance(a + axis * ((p - a).dot(axis) / axis.length_squared()).clamp(0., 1.)) - r
}
fn leather(p: Vec2, d: f32, detail: f32) -> Rgba<u8> {
    let shadow = (0.12 + 0.031 * p.y + 0.12 * (d + 4.).clamp(0., 3.)).clamp(0., 1.);
    let light = vec3(255., 255., 255.).lerp(vec3(182., 169., 231.), shadow);
    let ink = (d + 1.48).clamp(0., 1.).max(detail);
    let rgb = light.lerp(vec3(61., 39., 91.), ink);
    Rgba([
        rgb.x as u8,
        rgb.y as u8,
        rgb.z as u8,
        ((0.4 - d).clamp(0., 1.) * 255.) as u8,
    ])
}
fn cuff() -> Pic {
    Pic::from_fn(64, 104, |x, y| {
        let p = vec2(x as f32, y as f32) / 4. - vec2(8., 13.);
        let d = capsule(p, vec2(0., -5.), vec2(0., 5.), 4.6);
        leather(p, d, 0.)
    })
}
fn glove(style: usize) -> Pic {
    draw_glove(style, None)
}
// Roll the glove from knuckles-out at the cradle to palms-out at release.
// Project the joints rather than flipping the sprite halfway through the toss.
pub fn toss_frames() -> Vec<Pic> {
    (0..=24)
        .map(|i| draw_glove(0, Some(i as f32 / 24.)))
        .collect()
}
fn draw_glove(style: usize, spread: Option<f32>) -> Pic {
    // Fingertip coordinates are local to the palm, pointing right.
    let tips = [
        [(13., -5.), (13., 2.), (9., 8.), (5., -10.)],
        [(15., -9.), (19., 0.), (15., 9.), (3., -15.)],
        [(17., 4.), (10., 7.), (3., 8.), (5., -6.)],
        [(12., -3.), (12., 2.), (9., 6.), (6., -11.)],
        [(15., -5.), (17., 3.), (12., 10.), (4., -13.)],
    ][style];
    let roots = [vec2(3., -5.), vec2(4., 0.), vec2(3., 5.), vec2(-4., -4.)];
    let turn = spread.unwrap_or(0.);
    let (sin, cos) = (turn * std::f32::consts::PI).sin_cos();
    // The palm has thickness even in profile. The thumb folds across the
    // palm, then comes forward on the inside of each raised hand.
    let project = |p: Vec2, depth: f32| {
        let z = -p.y * sin + depth * cos;
        vec2(p.x, p.y * cos + depth * sin) * (76. / (76. - z))
    };
    let paths = std::array::from_fn::<_, 4, _>(|i| {
        let mut end = vec2(tips[i].0, tips[i].1);
        if spread.is_some() {
            let u = ((turn - [0.04, 0.10, 0.17, 0.][i]) / 0.83).clamp(0., 1.);
            let extended = [
                vec2(16., -7.),
                vec2(18.5, 0.),
                vec2(14., 7.5),
                vec2(4., -15.),
            ];
            end = end.lerp(extended[i], u * u * (3. - 2. * u));
        }
        let bend = match style {
            2 if i != 3 => vec2(2., -3.),
            0 | 4 if i != 3 => vec2(1., -1.3) * (1. - turn),
            _ => Vec2::ZERO,
        };
        let root = roots[i];
        let joint = (root + end) * 0.5 + bend;
        let z = if i == 3 { -5. } else { -2. };
        (
            project(root, 0.),
            project(joint, z * turn * 0.5),
            project(end, z * turn),
        )
    });
    let width = (cos * cos + 0.38 * sin * sin).sqrt();
    Pic::from_fn(192, 192, |x, y| {
        let p = vec2(x as f32, y as f32) / 4. - Vec2::splat(24.);
        let mut d = vec2(p.x + 1., p.y / width).length() - 10.3;
        let mut detail: f32 = 0.;
        for (i, &(root, joint, tip)) in paths.iter().enumerate() {
            let radius = if i == 3 {
                4.7
            } else if style == 3 {
                6.5
            } else {
                3.95
            };
            let f = capsule(p, root, joint, radius + 0.25).min(capsule(p, joint, tip, radius));
            let h = (1.5 - (f - d).abs()).max(0.);
            d = d.min(f) - h * h / 6.;
        }
        if style == 3 {
            let seam = |v: f32| ((v + 4.).rem_euclid(8.) - 4.).abs();
            detail = 0.25 * (1. - seam(p.x + p.y).min(seam(p.x - p.y))).max(0.);
        } else {
            for pair in paths[..3].windows(2) {
                let start = (pair[0].1 + pair[1].1) * 0.5;
                let end = (pair[0].2 + pair[1].2) * 0.5;
                let dir = (end - start).normalize_or_zero();
                let crease = capsule(p, start - dir * 2., end + dir * 3., 0.48);
                detail = detail.max((0.44 - crease).clamp(0., 0.72) * cos.abs());
            }
            if style == 1 || cos < 0. {
                let palm = if style == 1 { 1. } else { -cos };
                let palm_y = if style == 1 { p.y } else { -p.y };
                let arc = (vec2(p.x, palm_y).distance(vec2(-6., -9.)) - 8.).abs();
                if p.x > -6. && palm_y > -8. {
                    detail = detail.max((1. - arc).clamp(0., 0.52) * palm);
                }
            } else {
                for i in [-1., 0., 1.] {
                    let line = capsule(
                        p,
                        vec2(-5., 2.6 * i),
                        vec2(-2. + (1. - i.abs()), 3.3 * i),
                        0.51,
                    );
                    detail = detail.max((0.45 - line).clamp(0., 0.76) * cos);
                }
            }
        }
        leather(p, d, detail)
    })
}
pub fn poses() -> Vec<Pic> {
    (0..5).map(glove).chain([cuff()]).collect()
}
pub fn sleeve() -> Pic {
    Pic::from_fn(192, 112, |x, y| {
        let u = x as f32 / 4. - 24.;
        let v = y as f32 / 4. - 14.;
        let a = (u / 17.).clamp(-1., 1.);
        let bend = 8. * (0.5 - a * a);
        let d = vec2(u - 17. * a, v - bend).length() - 5.15;
        shade(d.max(u - 18.), 0.6 - (v - bend) * 0.08)
    })
}

// Rounded sleeves at two texels per point. A separate cell for each reach
// keeps the ink and rolled shoulder the same thickness on short and long arcs.
pub fn sleeves() -> Pic {
    let mut sheet = Pic::new(16 * 208, 41 * 72);
    for col in 0..16 {
        let half = 6. + col as f32 * 2.5;
        for row in 0..41 {
            let bend = (row as f32 - 20.) * 0.75;
            let bow = bend.abs().min(half * 0.95);
            let radius = (half * half + bow * bow) / (2. * bow.max(0.01));
            let sign = if bend < 0. { -1. } else { 1. };
            for y in 0..72 {
                for x in 0..208 {
                    let u = (x as f32 + 0.5) * 0.5 - 52.;
                    let v = ((y as f32 + 0.5) * 0.5 - 18.) * sign + bow * 0.5;
                    let h = v + radius - bow;
                    let outer = if bow == 0. {
                        v
                    } else {
                        vec2(u, h).length() - radius
                    };
                    let beyond = if bow == 0. {
                        u.abs() > half
                    } else {
                        u.abs() * (radius - bow) > h * half
                    };
                    let dist = if beyond {
                        vec2(u.abs() - half, v).length()
                    } else {
                        outer.abs()
                    };
                    let edge = dist - 5.2;
                    if edge > 0.35 {
                        continue;
                    }
                    // Paint a narrow lilac rim over a violet midtone. The
                    // inside of the elbow and the cuff occlude the key light.
                    let along = (u / half).clamp(-1., 1.);
                    let occlusion = 0.36 * along.abs().powi(3) + 0.19 * along.max(0.);
                    let highlight = (1. - ((outer + 1.0) / 5.).powi(2) - occlusion).clamp(0., 1.);
                    let violet = vec3(80., 48., 118.).lerp(vec3(178., 143., 210.), highlight);
                    let ink = (edge + 1.55).clamp(0., 1.);
                    let rgb = violet.lerp(vec3(47., 25., 76.), ink);
                    sheet.put_pixel(
                        col * 208 + x,
                        row * 72 + y,
                        Rgba([
                            rgb.x as u8,
                            rgb.y as u8,
                            rgb.z as u8,
                            ((0.35 - edge) * 400.).clamp(0., 255.) as u8,
                        ]),
                    );
                }
            }
        }
    }
    sheet
}
pub fn portrait(dst: &mut Pic, cx: i64, cy: i64) {
    for sign in [-1, 1] {
        for (p, dx, dy) in [(sleeve(), 56, 0), (cuff(), 49, 5), (glove(0), 42, 5)] {
            let p = roster::scaled(
                &p,
                match dx {
                    56 => 42,
                    49 => 12,
                    _ => 40,
                },
            );
            let p = if sign > 0 { flip_horizontal(&p) } else { p };
            overlay(
                dst,
                &p,
                cx + dx * sign - p.width() as i64 / 2,
                cy + dy - p.height() as i64 / 2,
            );
        }
    }
}

pub fn expressions(base: &Pic, drops: &Pic, poses: &Pic) -> Vec<Pic> {
    // Register the eyes to the animated body, feathering the cheeks into its lighting.
    [
        (168., 195.),
        (439., 194.),
        (719., 195.),
        (987., 195.),
        (512., 818.),
        (439., 433.),
        (716., 433.),
        (984., 433.),
        (159., 684.),
        (443., 684.),
        (716., 683.),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (cx, cy))| {
        let src = if k == 4 { poses } else { drops };
        let mut out = base.clone();
        for (x, y, c) in out.enumerate_pixels_mut() {
            let dx = x as f32 - 73.;
            let dy = y as f32 - 86.;
            let d = vec2(dx / 50., (dy - 1.) / 29.).length();
            if d > 1. {
                continue;
            }
            let z = if k == 4 { 1.35 } else { 0.91 };
            // Stop above the held fruit and cuffs on the source sheet.
            let bottom = [212, 213, 215, 215, 850, 452, 452, 452, 702, 703, 700][k];
            let sy = (cy + dy * z).round() as u32;
            if sy > bottom || k >= 8 && dy > 12. && dx.abs() > 17. {
                continue;
            }
            let p = src.get_pixel((cx + dx * z).round() as u32, sy);
            if dy > 10. && (p[2] < 144 || p[0] < 160) && (dx.abs() > 15. || dy > 20.) {
                continue;
            }
            let a = ((1. - d) * 5.).clamp(0., 1.)
                * ((bottom as f32 + 1. - sy as f32) / 3.).clamp(0., 1.);
            for i in 0..3 {
                c[i] = (a * p[i] as f32 + (1. - a) * c[i] as f32) as u8
            }
        }
        out
    })
    .collect()
}
pub fn ring() -> Pic {
    Pic::from_fn(192, 64, |x, y| {
        let d = vec2((x as f32 - 96.) / 90., (y as f32 - 32.) / 28.).length();
        let line = (d - 0.96).abs().min((d - 0.60).abs());
        Rgba([
            131,
            249,
            255,
            (220. * (1. - line * 18.).max(0.) + 50. * (1. - line * 5.).max(0.)) as u8,
        ])
    })
}
