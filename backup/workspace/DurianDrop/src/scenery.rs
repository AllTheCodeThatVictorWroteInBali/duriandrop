use super::*;

pub struct Sticker {
    pub at: Vec2,
    pub size: Vec2,
    pub face: Tex,
    pub border: Tex,
    pub gloss: Tex,
}

// Trace the connected enamel of each glyph. The cyan backing and purple
// outline are rebuilt from its silhouette, so a bounce exposes no old edges.
pub fn letters(
    title: &Pic,
    models: &[roster::Model],
    add: &mut impl FnMut(Pic) -> Tex,
) -> Vec<Sticker> {
    let mut parts = Vec::new();
    for (i, (x, y)) in [
        (59, 65),
        (114, 67),
        (177, 48),
        (225, 59),
        (266, 48),
        (312, 59),
        (107, 141),
        (164, 138),
        (218, 143),
        (276, 132),
    ]
    .into_iter()
    .enumerate()
    {
        let mut layer = Pic::new(432, 216);
        let mut stack = vec![(x, y)];
        while let Some((x, y)) = stack.pop() {
            if x < 32 || x >= 365 || y < 30 || y >= 199 || layer.get_pixel(x, y)[3] != 0 {
                continue;
            }
            let mut c = *title.get_pixel(x + 148, y + 76);
            let lit = if i < 6 {
                y < 121 && c[0] > 127 && c[0] > c[1].saturating_sub(12)
            } else {
                y >= 112 && x >= 91 && x < 314 && c[1] > 96 && c[2] > 85
            };
            if !lit {
                continue;
            }
            c[3] = 255;
            layer.put_pixel(x, y, c);
            stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        parts.push(sticker(layer, None, add));
    }
    for (k, x, y, size) in [
        (5, 37, 146, 42),
        (3, 67, 178, 48),
        (0, 238, 25, 34),
        (10, 363, 146, 114),
    ] {
        let mut layer = Pic::new(432, 216);
        stamp(&mut layer, &models[k].img, x, y, size);
        parts.push(sticker(layer, Some((&models[k].img, x, y, size)), add));
    }
    parts
}
pub const LOGO_SCALE: f32 = 4.;
const S: u32 = LOGO_SCALE as u32;

// Interpolate the original silhouettes, keeping their half-opacity edges in place.
// Recover a narrow antialiased edge and avoid black fringes on transparent pixels.
fn stencil(pic: &Pic, rgb: [u8; 3]) -> Pic {
    use ::image::{GrayImage, Luma, imageops::*};
    let mask = GrayImage::from_fn(pic.width(), pic.height(), |x, y| {
        Luma([pic.get_pixel(x, y)[3]])
    });
    let alpha = resize(
        &blur(&mask, 1.38),
        pic.width() * S,
        pic.height() * S,
        FilterType::CatmullRom,
    );
    Pic::from_fn(alpha.width(), alpha.height(), |x, y| {
        let a = alpha.get_pixel(x, y)[0] as f32;
        Rgba([
            rgb[0],
            rgb[1],
            rgb[2],
            ((a - 127.5) * 5. + 127.5).clamp(0., 255.) as u8,
        ])
    })
}

fn sticker(
    layer: Pic,
    original: Option<(&Pic, i64, i64, u32)>,
    add: &mut impl FnMut(Pic) -> Tex,
) -> Sticker {
    let (mut x0, mut y0, mut x1, mut y1) = (432, 216, 0, 0);
    for (x, y, c) in layer.enumerate_pixels() {
        if c[3] > 100 {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    assert!(x1 > x0 && y1 > y0, "missing logo element");
    let size = vec2((x1 - x0 + 25) as f32, (y1 - y0 + 25) as f32);
    let mut face = Pic::new(size.x as u32, size.y as u32);
    let mut border = face.clone();
    let mut gloss = face.clone();
    let mut ink = face.clone();
    for (x, y, p) in layer.enumerate_pixels() {
        if p[3] < 90 {
            continue;
        }
        let (u, v) = (x - x0.min(x) + 12, y - y0.min(y) + 12);
        if u >= face.width() || v >= face.height() {
            continue;
        }
        face.put_pixel(u, v, *p);
        gloss.put_pixel(u, v, Rgba([255, 255, 255, p[3]]));
        if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
            layer
                .get_pixel_checked((x as i32 + dx) as u32, (y as i32 + dy) as u32)
                .is_none_or(|c| c[3] < 90)
        }) {
            oval(&mut border, u as i32, v as i32 + 1, 10, 10, [87, 221, 246]);
            oval(&mut ink, u as i32, v as i32 + 1, 5, 6, [48, 19, 84]);
        }
    }
    use ::image::imageops::{FilterType, overlay, resize};
    let mut ink = stencil(&ink, [48, 19, 84]);
    let border = stencil(&border, [87, 221, 246]);
    let mut gloss = stencil(&gloss, [255; 3]);
    let mut paint = Pic::new(ink.width(), ink.height());
    if let Some((src, x, y, d)) = original {
        // Sample the same roster cutout at its native detail before scaling.
        let low = roster::scaled(src, d);
        let (w, h) = low.dimensions();
        let left = (x - i64::from(w / 2) - i64::from(x0) + 12) * i64::from(S);
        let top = (y - i64::from(h / 2) - i64::from(y0) + 12) * i64::from(S);
        overlay(
            &mut paint,
            &resize(src, w * S, h * S, FilterType::Lanczos3),
            left,
            top,
        );
        for (m, c) in gloss.pixels_mut().zip(paint.pixels()) {
            m[3] = c[3];
        }
    } else {
        // Preserve the painted gradients and glints. Divide out the black
        // background of the sampled edge before applying the smooth mask.
        paint = resize(&face, ink.width(), ink.height(), FilterType::CatmullRom);
        for (p, m) in paint.pixels_mut().zip(gloss.pixels()) {
            let a = p[3].max(1) as f32;
            for k in 0..3 {
                p[k] = (p[k] as f32 * 255. / a).round() as u8;
            }
            p[3] = m[3].min(p[3].saturating_mul(4));
        }
    }
    overlay(&mut ink, &paint, 0, 0);
    Sticker {
        at: vec2((x0 + x1 + 1) as f32 * 0.5, (y0 + y1 + 1) as f32 * 0.5),
        size,
        face: add(ink),
        border: add(border),
        gloss: add(gloss),
    }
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
