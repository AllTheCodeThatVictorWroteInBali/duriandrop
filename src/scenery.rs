use super::*;

pub struct Sticker {
    pub at: Vec2,
    pub size: Vec2,
    pub face: Tex,
    pub border: Tex,
    pub gloss: Tex,
}

// Each 4x strip contains the backing, painted face and specular mask.
// Keep layout in logical pixels and sample the masks in texture pixels.
pub const LOGO_SCALE: f32 = 4.;
pub fn letters(add: &mut impl FnMut(Pic) -> Tex) -> Vec<Sticker> {
    let strips: [(f32, f32, &[u8]); 14] = include!("../art/logo/positions.rs");
    strips
        .into_iter()
        .map(|(x, y, data)| {
            let strip = ::image::load_from_memory(data).unwrap().into_rgba8();
            let w = strip.width() / 3;
            let h = strip.height();
            let mut layer = |i: u32| add(cut(&strip, i * w, 0, w, h));
            Sticker {
                at: vec2(x, y),
                size: vec2(w as f32, h as f32) / LOGO_SCALE,
                border: layer(0),
                face: layer(1),
                gloss: layer(2),
            }
        })
        .collect()
}

// A blade grows upward from its stem. Cut lobes into the wide variety
// and keep the midrib intact so each leaf can pivot at its root.
pub fn blade(lobed: bool) -> Pic {
    Pic::from_fn(192, 240, |x, y| {
        let t = 1. - y as f32 / 240.;
        let u = x as f32 / 96. - 1. - 0.12 * (t * 3.14).sin();
        let radius = if lobed {
            0.83 * (t * 3.14).sin().powf(0.55)
        } else {
            0.78 * (t * 3.14).sin().powf(0.9)
        };
        let r = u.abs() / radius.max(0.001);
        let phase = (t - 0.19 * r + 0.03 * u.signum()) * 5.4;
        let slit = lobed
            && r > 0.24
            && t > 0.14
            && t < 0.89
            && (phase.fract() - 0.5).abs() < 0.135 * (r * 1.5).min(1.);
        let alpha = if slit {
            0.
        } else {
            ((radius - u.abs()) * 90.).clamp(0., 1.)
        };
        let value = if u.abs() < 0.013 {
            234.
        } else {
            152. + t * 72. + u.signum() * 14. - r * 14.
        };
        Rgba([value as u8, value as u8, 255, (255. * alpha) as u8])
    })
}
pub fn clear_foliage(bg: &mut Pic, id: usize) {
    let edge = match id {
        2 => 139,
        3 => 121,
        4 => 135,
        _ => 145,
    };
    for side in [false, true] {
        let px = |i| if side { 719 - i } else { i };
        for y in 452..584 {
            let w = if y < 478 {
                if matches!(id, 1 | 7) && !side { 0 } else { 68 }
            } else {
                edge
            };
            for x in 0..w {
                let t = (y - 452) as f32 / 132.;
                let q = bg.get_pixel_mut(px(x), y);
                let blend = ((w - x) as f32 / 10.).min(1.) * ((y - 452) as f32 / 8.).min(1.);
                for j in 0..3 {
                    let base = [62., 29., 98.][j] + t * [16., 6., 12.][j] + x as f32 * 0.038;
                    q[j] = (q[j] as f32 * (1. - blend) + base * blend) as u8;
                }
            }
        }
        if id == 0 {
            for y in 0..163 {
                let w = if y < 65 {
                    if side { 144 } else { 191 }
                } else if y < 110 {
                    108
                } else {
                    65
                };
                for x in 0..w {
                    let p = bg.get_pixel_mut(px(x), y);
                    let t = y as f32 / 163.;
                    *p = Rgba([
                        (31. + 10. * t) as u8,
                        (15. + 6. * t) as u8,
                        (54. + 21. * t) as u8,
                        255,
                    ]);
                }
            }
        }
    }
    for (x, y) in [(99, 449), (669, 293)] {
        if id == 2 && x == 669 {
            continue;
        }
        patch(bg, x - 17, y - 15, 34, 31);
    }
}
pub fn crown() -> Pic {
    let mut pic = Pic::new(120, 84);
    for (x, y, c) in pic.enumerate_pixels_mut() {
        let d = (x as i32 - 60).abs() as f32;
        let top = (6. + d * 1.22).min(18. + (54. - d) * 0.82);
        let edge = (y as f32 - top)
            .min(76. - y as f32)
            .min(56. - d - y as f32 * 0.19);
        if edge > 0. {
            *c = if edge < 4. {
                Rgba([109, 55, 55, 255])
            } else {
                Rgba([255, (247. - y as f32 * 1.2) as u8, 71, 255])
            };
        }
    }
    for (x, y) in [(7, 19), (60, 8), (112, 19)] {
        oval(&mut pic, x, y, 7, 7, [255, 251, 145]);
    }
    oval(&mut pic, 60, 53, 8, 11, [234, 55, 116]);
    oval(&mut pic, 58, 50, 3, 3, [255, 226, 212]);
    pic
}
