use super::*;
use ::image::{Rgba, RgbaImage as Pic, imageops::crop_imm};
use ab_glyph::{Font, FontRef, ScaleFont, point};
#[path = "hands.rs"]
mod hands;
#[path = "scenery.rs"]
mod scenery;
pub use scenery::LOGO_SCALE;
pub type Tex = Handle<Image>;
#[derive(Resource)]
pub struct Art {
    pub bg: Vec<Tex>,
    pub illustrations: Vec<(Page, usize, Vec2, f32)>,
    pub pinch: [PinchArt; 10],
    pub painted: Vec<Tex>,
    pub faces: Vec<Vec<Tex>>,
    pub crest: [[f32; 12]; 10],
    pub heart: Tex,
    pub crown: Tex,
    pub puff: Tex,
    pub fruit: Vec<Vec<Tex>>,
    pub dims: [Vec2; 11],
    pub icons: Vec<Vec<Tex>>,
    pub cloud: Vec<Tex>,
    pub glyphs: Vec<(Tex, f32)>,
    pub frame: Tex,
    pub card_frame: Tex,
    pub star: Tex,
    pub logo: Vec<scenery::Sticker>,
    pub blades: [Tex; 2],
    pub mascot: [Tex; 2],
    pub halo: Tex,
    pub wing: Tex,
    pub gloves: Vec<Tex>,
    pub toss_gloves: Vec<Tex>,
    pub expressions: Vec<Tex>,
    pub ring: Tex,
    pub arm: Tex,
    pub cast: Vec<([Tex; 2], Vec2, Vec2)>,
}
fn clear_sky(p: &mut Pic, x: u32, y: u32, w: u32, h: u32, top: [f32; 3], bottom: [f32; 3]) {
    for j in 0..h {
        for i in 0..w {
            let alpha = (i.min(w - i).min(j).min(h - j) as f32 / 13.).min(1.);
            let c = p.get_pixel_mut(x + i, y + j);
            for b in 0..3 {
                let v = top[b] + (bottom[b] - top[b]) * j as f32 / h as f32;
                c[b] = (c[b] as f32 * (1. - alpha) + v * alpha) as u8;
            }
        }
    }
}
fn oval(p: &mut Pic, x: i32, y: i32, rx: i32, ry: i32, col: [u8; 3]) {
    for j in -ry..=ry {
        for i in -rx..=rx {
            if (i * ry).pow(2) + (j * rx).pow(2) <= (rx * ry).pow(2) {
                if let Some(px) = p.get_pixel_mut_checked((x + i) as u32, (y + j) as u32) {
                    *px = Rgba([col[0], col[1], col[2], 255]);
                }
            }
        }
    }
}
fn cut(p: &Pic, x: u32, y: u32, w: u32, h: u32) -> Pic {
    crop_imm(p, x, y, w, h).to_image()
}
fn patch(p: &mut Pic, x: u32, y: u32, w: u32, h: u32) {
    for j in y..y + h {
        let a = *p.get_pixel(x - 1, j);
        let b = *p.get_pixel(x + w, j);
        for i in x..x + w {
            let u = (i - x) as f32 / w as f32;
            p.put_pixel(
                i,
                j,
                Rgba(std::array::from_fn(|k| {
                    (a[k] as f32 * (1. - u) + b[k] as f32 * u) as u8
                })),
            )
        }
    }
}
fn polygon(p: &mut Pic, pts: &[(i32, i32)], x: i32, y: i32) {
    for (i, j, c) in p.enumerate_pixels_mut() {
        let a = i as i32 + x;
        let b = j as i32 + y;
        let mut inside = false;
        for (k, &(u, v)) in pts.iter().enumerate() {
            let (s, t) = pts[(k + 1) % pts.len()];
            if (v > b) != (t > b)
                && (a as f32) < u as f32 + ((b - v) * (s - u)) as f32 / (t - v) as f32
            {
                inside = !inside
            }
        }
        if !inside {
            c[3] = 0
        }
    }
}
#[path = "roster.rs"]
mod roster;
use roster::{ensemble, extract, stamp};
pub fn setup(mut cmd: Commands, mut imgs: ResMut<Assets<Image>>) {
    #[cfg(not(target_arch = "wasm32"))]
    cmd.spawn(Camera2d);
    #[cfg(target_arch = "wasm32")]
    cmd.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: 720.,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
    let mut add = |p: Pic| imgs.add(Image::from_dynamic(p.into(), true, default()));
    let read = |b: &[u8]| ::image::load_from_memory(b).unwrap().into_rgba8();
    macro_rules! pic {
        ($n:literal) => {
            read(include_bytes!(concat!("../art/", $n, ".png")))
        };
    }
    let mut title = pic!("50671");
    let mut help = pic!("27489");
    let mut play = pic!("af148");
    let mut end = pic!("84259");
    let mut rank = pic!("8a2a6");
    let mut pause = pic!("3ef44");

    let mut sheet = pic!("revised");
    let lychee = pic!("lychee-drop");
    let mut heart = cut(&lychee, 784, 653, 33, 28);
    for p in heart.pixels_mut() {
        p[3] = ((p[0] as f32 - 148.) * 3.5).clamp(0., 255.) as u8;
    }
    let models: Vec<_> = (0..12).map(|k| extract(&sheet, k)).collect();
    // Clear the old printed labels before drawing the replacement type.
    patch(&mut help, 160, 490, 77, 17);
    patch(&mut sheet, 366, 297, 149, 28);
    if std::env::var_os("DURIAN_REVIEW").is_some() {
        let mut lineup = Pic::from_pixel(800, 600, Rgba([70, 92, 156, 255]));
        for (i, m) in models.iter().enumerate() {
            stamp(
                &mut lineup,
                &m.img,
                100 + (i % 4) as i64 * 200,
                100 + (i / 4) as i64 * 200,
                178,
            );
        }
        let _ = lineup.save("lineup.png");
        let mut review = Pic::from_pixel(960, 756, Rgba([26, 17, 54, 255]));
        let font = FontRef::try_from_slice(include_bytes!("../art/FiraSans-Bold.ttf")).unwrap();
        let f = font.as_scaled(24.);
        for (k, m) in models.iter().enumerate() {
            let cx = (k % 4) as i64 * 240 + 120;
            let cy = (k / 4) as i64 * 252 + 108;
            let mut image = m.img.clone();
            if k < 11 {
                for (x, y, c) in image.enumerate_pixels_mut() {
                    if shape::outline_distance(k, vec2(x as f32, y as f32)).abs() < 1. {
                        *c = Rgba([77, 255, 250, 255]);
                    }
                }
            }
            ::image::imageops::overlay(
                &mut review,
                &image,
                cx - image.width() as i64 / 2,
                cy - image.height() as i64 / 2,
            );
            let label = NAMES.get(k).unwrap_or(&"Cloud Dropper").to_uppercase();
            let mut at = cx as f32
                - label
                    .chars()
                    .map(|c| f.h_advance(f.glyph_id(c)))
                    .sum::<f32>()
                    * 0.5;
            for c in label.chars() {
                let id = f.glyph_id(c);
                if let Some(g) =
                    font.outline_glyph(id.with_scale_and_position(24., point(at, cy as f32 + 123.)))
                {
                    let origin = g.px_bounds().min;
                    g.draw(|x, y, v| {
                        let p = review.get_pixel_mut(origin.x as u32 + x, origin.y as u32 + y);
                        for j in 0..3 {
                            p[j] = (p[j] as f32 * (1. - v) + [232., 222., 255.][j] * v) as u8;
                        }
                    });
                }
                at += f.h_advance(id);
            }
        }
        let _ = review.save("contacts.png");
        let _ = models[10].img.save("mascot.png");
    }
    ensemble(&mut title);
    let cast = roster::CAST
        .iter()
        .map(|&(k, x, y, size)| {
            let open = roster::scaled(&models[k].img, size);
            let closed = roster::scaled(&models[k].frames(false)[1], size);
            let dims = vec2(open.width() as f32, open.height() as f32);
            let pos = vec2(x as f32, y as f32) + (dims % Vec2::splat(2.)) * 0.5;
            ([add(open), add(closed)], pos, dims)
        })
        .collect();
    let mut feather = cut(&sheet, 886, 651, 44, 57);
    polygon(
        &mut feather,
        &[
            (888, 664),
            (891, 655),
            (896, 654),
            (910, 667),
            (926, 677),
            (929, 691),
            (917, 705),
            (905, 705),
            (897, 697),
            (897, 694),
            (890, 689),
            (887, 678),
            (891, 674),
            (896, 675),
        ],
        886,
        651,
    );
    let mut full = Pic::new(192, 140);
    ::image::imageops::overlay(&mut full, &models[11].img, 22, 0);
    patch(&mut title, 414, 27, 112, 75);
    let logo = scenery::letters(&title, &models, &mut |pic| {
        // One filtered 2x level keeps the small rotating HUD crisp without
        // letting the GPU select a blurry subpixel version.
        let (w, h) = pic.dimensions();
        let half = ::image::imageops::resize(
            &pic,
            w / 2,
            h / 2,
            ::image::imageops::FilterType::CatmullRom,
        );
        let mut image = Image::from_dynamic(pic.into(), true, default());
        image.sampler = bevy::image::ImageSampler::linear();
        image
            .data
            .as_mut()
            .unwrap()
            .extend_from_slice(half.as_raw());
        image.texture_descriptor.mip_level_count = 2;
        imgs.add(image)
    });
    let mut add = |p: Pic| imgs.add(Image::from_dynamic(p.into(), true, default()));
    clear_sky(
        &mut title,
        142,
        19,
        441,
        282,
        [32., 15., 55.],
        [47., 26., 91.],
    );
    clear_sky(&mut play, 5, 16, 276, 165, [32., 16., 54.], [42., 23., 78.]);
    patch(&mut title, 198, 504, 325, 27);
    patch(&mut title, 10, 694, 47, 20);

    // The reference menus have a fixed pointer baked into the first option.
    // Mirror the clean edge to preserve the bevel, keeping the label centered.
    for y in 534..574 {
        for x in 255..292 {
            title.put_pixel(x, y, *title.get_pixel(719 - x, y));
        }
    }
    patch(&mut title, 292, 544, 22, 19);
    let mut sleepy = full.clone();
    ::image::imageops::overlay(&mut sleepy, &models[11].frames(true)[1], 22, 0);
    hands::portrait(&mut full, 96, 114);
    hands::portrait(&mut sleepy, 96, 114);

    let mascot = [add(full.clone()), add(sleepy)];
    let halo = add(Pic::from_fn(64, 64, |x, y| {
        let d = vec2(x as f32 - 31.5, y as f32 - 31.5).length() / 32.;
        Rgba([255, 255, 255, (255. * (1. - d).max(0.).powi(3)) as u8])
    }));
    patch(&mut play, 610, 61, 17, 16);
    oval(&mut play, 616, 101, 30, 30, [48, 26, 83]);
    stamp(&mut play, &models[10].img, 616, 95, 64);
    // Pre-filter small icons to preserve fine spikes and filaments.
    let mut fruit = Vec::new();
    let mut icons = Vec::new();
    for model in &models[..11] {
        let frames = model.frames(false);
        icons.push(
            frames
                .iter()
                .map(|frame| add(roster::scaled(frame, 36)))
                .collect(),
        );
        // Prefilter fine scales and hairs for the smaller board sprites.
        let max_dim = [58, 76, 90, 104, 116, 132, 160, 164, 174, 180, 190][fruit.len()];
        fruit.push(
            frames
                .into_iter()
                .map(|frame| {
                    if frame.width().max(frame.height()) > max_dim {
                        add(roster::scaled(&frame, max_dim))
                    } else {
                        add(frame)
                    }
                })
                .collect(),
        );
    }
    let clouds = models[11].frames(true).into_iter().map(&mut add).collect();
    let wing = add(feather);
    patch(&mut play, 277, 74, 166, 146);
    patch(&mut play, 355, 219, 10, 104);
    patch(&mut play, 477, 64, 56, 45);
    patch(&mut play, 45, 232, 99, 35);
    patch(&mut play, 54, 286, 78, 23);
    for y in 323..643 {
        for x in 193..528 {
            let mut c = *play.get_pixel(x, 322);
            let v = (y - 323) as f32 / 320.;
            for i in 0..3 {
                c[i] = (c[i] as f32 + v * [13., -15., 8.][i]) as u8
            }
            play.put_pixel(x, y, c)
        }
    }
    // Repaint the translucent annulus, keeping its luminous borders and durian.
    for y in 105..255 {
        for x in 530..696 {
            let v = vec2(x as f32 - 613., y as f32 - 172.);
            let d = v.length();
            if d > 48.
                && d < 82.
                && vec2(x as f32 - 616., y as f32 - 101.).length() > 30.
                && !(x < 590 && y < 122)
            {
                let a = ((v.x + 81.) / 162.).clamp(0., 1.);
                let light = (d - 64.).abs() * 1.2;
                play.put_pixel(
                    x,
                    y,
                    Rgba([
                        (54. + a * 108. + light) as u8,
                        (162. - a * 87. + light) as u8,
                        (184. + light) as u8,
                        255,
                    ]),
                );
            }
        }
    }
    patch(&mut pause, 273, 248, 175, 22);
    patch(&mut pause, 310, 552, 55, 45);
    // Restore the lower right of Resume from the clean upper bevel.
    for y in 313..=332 {
        for x in 449..=468 {
            pause.put_pixel(x, y, *pause.get_pixel(x, 625 - y));
        }
    }
    for (x, y, c) in pause.enumerate_pixels_mut() {
        if y >= 678 {
            continue;
        }
        let corner = vec2(
            (x.abs_diff(360) as f32 - 125.).max(0.),
            (y.abs_diff(417) as f32 - 199.).max(0.),
        )
        .length();
        let inside = corner <= 12.;
        let title = (238..=490).contains(&x)
            && (if (274..440).contains(&x) {
                (181..=228).contains(&y)
            } else {
                (168..=237).contains(&y)
            })
            && (c[0] > 117 || c[1] > 115 || c[2] > 160);
        let button = (251..=468).contains(&x)
            && ((242..=277).contains(&y)
                || (294..=516).contains(&y) && (y - 294) % 46 <= 38
                || (534..=611).contains(&y));
        if !title && !button {
            *c = if !inside {
                Rgba([0, 0, 0, 0])
            } else if corner >= 10. {
                Rgba([203, 151, 239, 235])
            } else {
                Rgba([43, 24, 70, 217])
            }
        }
    }
    for (x, y, w, h) in [
        (289, 317, 142, 49),
        (287, 366, 146, 24),
        (466, 403, 63, 22),
        (382, 434, 145, 29),
        (469, 470, 60, 24),
    ] {
        patch(&mut end, x, y, w, h)
    }
    for y in [288, 333, 378, 423, 468, 513, 566] {
        patch(&mut rank, 412, y - 16, 65, 32)
    }
    patch(&mut rank, 151, 552, 77, 28);
    patch(&mut rank, 502, 552, 65, 28);
    // Expand the glass without stretching the surrounding HUD.
    stamp(&mut pause, &models[10].img, 463, 202, 64);
    for (k, (x, y)) in WHEEL.into_iter().enumerate() {
        let px = 423 + (x - 613) * 35 / 100;
        let py = 575 + (y - 172) * 35 / 100;
        oval(&mut pause, px, py, 4, 4, [88, 76, 143]);
        stamp(&mut pause, &models[k].img, px as i64, py as i64, 10);
    }
    stamp(&mut pause, &models[10].img, 424, 549, 22);
    stamp(&mut rank, &models[10].img, 586, 115, 50);
    roster::overflow(&mut end, &models);
    // Technique panel replaces the sample ranking rows.
    for y in 339u32..473 {
        for x in 33u32..157 {
            let d = vec2(
                (x.abs_diff(95u32) as f32 - 50.).max(0.),
                (y.abs_diff(406u32) as f32 - 55.).max(0.),
            )
            .length();
            if d < 12. {
                let v = (y - 339) as f32 / 134.;
                play.put_pixel(
                    x,
                    y,
                    Rgba([(38. + 17. * v) as u8, 31, (75. + 28. * v) as u8, 255]),
                );
            }
        }
    }
    let mut wide = play.clone();
    for y in 188..489 {
        for x in 0..169 {
            wide.put_pixel(x, y, *play.get_pixel((x + 19).min(171), y));
        }
    }
    for y in 218..668 {
        let span = if y < 266 { 166 + (y - 218) } else { 215 };
        for x in 360 - span..360 + span {
            let src = 360.0 + (x as f32 - 360.) * 167. / 195.;
            wide.put_pixel(x, y, *play.get_pixel(src.round() as u32, y));
        }
        if y >= 266 {
            for x in 550..577 {
                wide.put_pixel(
                    x,
                    y,
                    *play.get_pixel((360. + (x as f32 - 360.) * 167. / 195.).round() as u32, y),
                );
            }
        }
    }
    let mut illustrations = Vec::new();
    let mut actor = |page, k, x: u32, y: u32, size: u32| {
        illustrations.push((page, k, vec2(x as f32, y as f32), size as f32));
    };
    for (k, (x, y, w, h)) in [
        (100, 462, 44, 53),
        (198, 462, 48, 53),
        (295, 462, 50, 53),
        (396, 462, 50, 55),
        (499, 462, 58, 54),
        (112, 554, 55, 69),
        (208, 554, 55, 69),
        (307, 554, 57, 69),
        (403, 554, 54, 69),
        (498, 554, 56, 69),
        (610, 528, 105, 117),
    ]
    .into_iter()
    .enumerate()
    {
        if k == 10 {
            for j in 474..586 {
                for i in 560..665 {
                    if (j < 485 && i < 580) || (j > 548 && i < 564) {
                        continue;
                    }
                    help.put_pixel(i, j, *help.get_pixel(667, j));
                }
            }
        } else {
            patch(&mut help, x - w / 2, y - h / 2, w, h);
        }
        actor(Help, k, x, y, if k == 10 { 110 } else { h - 2 });
    }
    // Clear the printed drop so the fruit can travel from the cloud to the pile.
    patch(&mut help, 124, 250, 29, 31);
    patch(&mut help, 384, 189, 42, 48);
    patch(&mut help, 297, 186, 43, 53);
    patch(&mut help, 265, 263, 91, 52);
    for y in 242..324 {
        for x in 385..454 {
            let d = vec2((x as f32 - 419.) / 32., (y as f32 - 285.) / 39.).length();
            let alpha = ((1.08 - d) * 6.).clamp(0., 1.);
            let c = help.get_pixel_mut(x, y);
            for i in 0..3 {
                c[i] = (c[i] as f32 * (1. - alpha) + [68., 58., 117.][i] * alpha) as u8;
            }
        }
    }
    for (k, x, y, s) in [
        (0, 138, 266, 29),
        (1, 113, 298, 27),
        (2, 139, 298, 28),
        (5, 165, 298, 29),
        (0, 319, 214, 46),
        (1, 405, 213, 47),
        (1, 289, 289, 49),
        (1, 333, 289, 49),
        (2, 418, 284, 68),
        (10, 585, 318, 88),
        (10, 542, 83, 73),
    ] {
        actor(Help, k, x, y, s);
    }
    stamp(&mut help, &full, 167, 77, 89);
    stamp(&mut help, &full, 138, 203, 76);
    let mut mode = pic!("63bcd");
    // Restore the violet glow around the stopwatch before placing the fruit.
    for j in 146..274 {
        for i in 373..579 {
            let d = vec2(i as f32 - 476., j as f32 - 218.).length();
            if d < 43.
                || (463..488).contains(&i) && (161..180).contains(&j)
                || ((440..455).contains(&i) || (497..512).contains(&i)) && (175..192).contains(&j)
            {
                continue;
            }
            let glow = (1. - d / 108.).max(0.);
            let c = mode.get_pixel_mut(i, j);
            let weight = ((d - 43.) / 4.).clamp(0., 1.);
            for (ch, base) in [77., 48., 113.].into_iter().enumerate() {
                c[ch] = (c[ch] as f32 * (1. - weight)
                    + (base + glow * [47., 20., 37.][ch]) * weight) as u8;
            }
        }
    }
    for (k, x, y, _w, h) in [
        (8, 416, 184, 32, 44),
        (5, 400, 218, 29, 32),
        (1, 423, 248, 32, 31),
        (0, 533, 181, 33, 34),
        (6, 549, 214, 26, 26),
        (3, 533, 248, 32, 33),
    ] {
        actor(Mode, k, x, y, h + 2);
    }
    patch(&mut mode, 195, 156, 99, 112);
    for y in 397..515 {
        for x in 145..346 {
            let d = vec2((x as f32 - 245.) / 110., (y as f32 - 455.) / 80.).length();
            let c = mode.get_pixel_mut(x, y);
            let glow = (1. - d).max(0.);
            let a = ((1.18 - d) * 6.).clamp(0., 1.);
            for i in 0..3 {
                c[i] = (c[i] as f32 * (1. - a)
                    + ([91., 58., 128.][i] + glow * [48., 15., 13.][i]) * a)
                    as u8;
            }
        }
    }
    for j in 226..261 {
        for i in 178..311 {
            mode.put_pixel(i, j, *mode.get_pixel(268, 217));
        }
    }
    for j in 445..509 {
        for i in 487..552 {
            let d = vec2(i as f32 - 518., j as f32 - 478.).length();
            if d < 29. {
                let c = mode.get_pixel_mut(i, j);
                let a = ((29. - d) / 6.).clamp(0., 1.);
                for b in 0..3 {
                    c[b] = (c[b] as f32 * (1. - a) + [245., 186., 102.][b] * a) as u8;
                }
            }
        }
    }
    for (k, x, y, s) in [(0, 193, 244, 35), (3, 297, 245, 31), (10, 518, 478, 69)] {
        actor(Mode, k, x, y, s);
    }
    for (x, y, size) in [(244, 211, 108), (205, 451, 95), (284, 451, 95)] {
        actor(Mode, 10, x, y, size);
    }
    for y in 254..302 {
        for x in 323..365 {
            mode.put_pixel(x, y, *mode.get_pixel(488 - x, y));
        }
    }
    patch(&mut mode, 266, 634, 19, 21);
    for y in 634..655 {
        for x in 278..443 {
            mode.put_pixel(x, y, *mode.get_pixel(x + 9, y));
        }
    }
    patch(&mut mode, 443, 634, 9, 21);
    let bg = vec![title, play, end, rank, mode, pause, help, wide, sheet]
        .into_iter()
        .enumerate()
        .map(|(id, mut pic)| {
            if matches!(id, 0..=4 | 7) {
                scenery::clear_foliage(&mut pic, id);
            }
            add(pic)
        })
        .collect();
    let font = FontRef::try_from_slice(include_bytes!("../art/FiraSans-Bold.ttf")).unwrap();
    let f = font.as_scaled(54.);
    let glyphs = (32u8..127)
        .map(|a| {
            let id = f.glyph_id(a as char);
            let mut p = Pic::new(64, 64);
            if let Some(g) = font.outline_glyph(id.with_scale_and_position(54., point(5., 47.))) {
                let b = g.px_bounds();
                g.draw(|x, y, c| {
                    p.put_pixel(
                        x + b.min.x as u32,
                        y + b.min.y as u32,
                        Rgba([255, 255, 255, (c * 255.) as u8]),
                    )
                })
            }
            (add(p), f.h_advance(id))
        })
        .collect();
    let frame = add(Pic::from_fn(180, 36, |x, y| {
        let d = Vec2::new(
            (x.abs_diff(90) as f32 - 82.).max(0.),
            (y.abs_diff(18) as f32 - 10.).max(0.),
        )
        .length();
        Rgba([
            90,
            244,
            255,
            if d > 7. {
                0
            } else if d > 5. {
                245
            } else {
                48
            },
        ])
    }));
    let star = add(Pic::from_fn(32, 32, |x, y| {
        let d = (x.abs_diff(16) as f32 / 16.).sqrt() + (y.abs_diff(16) as f32 / 16.).sqrt();
        Rgba([255, 255, 255, ((1.18 - d) * 600.).clamp(0., 255.) as u8])
    }));
    let drop_sheet = pic!("drops");
    let pose_sheet = pic!("poses");
    let pinch = [
        pinch_art(&pic!("apple-drop"), 0, &mut add),
        pinch_art(&lychee, 1, &mut add),
        pinch_art(&pic!("snake-drop"), 2, &mut add),
        pinch_art(&pic!("passion-drop"), 3, &mut add),
        star_toss_art(&pic!("star-drop"), &mut add),
        mangosteen_art(&pic!("mangosteen-drop"), &mut add),
        dragon_art(&pic!("dragon-drop"), &mut add),
        mango_art(&pic!("mango-drop"), &mut add),
        papaya_art(&pic!("papaya-drop"), &mut add),
        jackfruit_art(&pic!("jackfruit-drop"), &mut add),
    ];
    let mut art = Art {
        pinch,
        painted: vec![],
        faces: vec![],
        crest: [[0.; 12]; 10],
        heart: add(heart),
        crown: add(scenery::crown()),
        puff: add(Pic::from_fn(48, 48, |x, y| {
            let d = vec2(x as f32 - 24., y as f32 - 24.).length();
            Rgba([255, 255, 255, (255. * (23. - d).clamp(0., 1.)) as u8])
        })),
        bg,
        illustrations,
        fruit,
        icons,
        dims: std::array::from_fn(|i| {
            vec2(models[i].img.width() as f32, models[i].img.height() as f32)
        }),
        cloud: clouds,
        glyphs,
        frame,
        card_frame: add(Pic::from_fn(216, 226, |x, y| {
            let edge = vec2(
                ((x as f32 - 107.5).abs() - 93.).max(0.),
                ((y as f32 - 112.5).abs() - 98.).max(0.),
            )
            .length();
            let line = (1. - ((edge - 13.).abs() - 0.72).max(0.)).clamp(0., 1.);
            Rgba([
                106,
                242,
                255,
                (line * 222. + (14. - edge).clamp(0., 1.) * 23.) as u8,
            ])
        })),
        star,
        cast,
        logo,
        blades: [add(scenery::blade(false)), add(scenery::blade(true))],
        mascot,
        halo,
        wing,
        toss_gloves: hands::toss_frames().into_iter().map(&mut add).collect(),
        gloves: hands::poses().into_iter().map(&mut add).collect(),
        expressions: hands::expressions(&models[11].img, &drop_sheet, &pose_sheet)
            .into_iter()
            .map(&mut add)
            .collect(),
        ring: add(hands::ring()),
        arm: add(hands::sleeves()),
    };
    art.faces = acting_faces(&art.pinch, &mut imgs);
    for (k, set) in art.pinch.iter().enumerate() {
        for (i, handle) in set.cloud.iter().enumerate() {
            art.crest[k][i] = crest(imgs.get(handle).unwrap());
        }
    }
    // Some gestures reuse a cel. Apply the shared palette only once per texture.
    let mut seen = std::collections::HashSet::new();
    for handle in art
        .pinch
        .iter()
        .flat_map(|p| &p.cloud)
        .chain(art.faces.iter().flatten())
        .chain(&art.mascot)
        .chain(&art.cloud)
        .chain(&art.expressions)
        .chain(&art.gloves)
        .chain(&art.toss_gloves)
        .chain([&art.wing])
    {
        if seen.insert(handle.id()) {
            for px in imgs
                .get_mut(handle)
                .unwrap()
                .data
                .as_mut()
                .unwrap()
                .chunks_exact_mut(4)
            {
                cloud_color(px);
            }
        }
    }
    art.painted = painted_hands(&art.pinch, &mut imgs);
    cmd.insert_resource(art);
}
// Registered to each cloud's face, not to the panel edges. Keeping the cuff,
// fingers and sleeve on one cel preserves the illustrated overlaps at the clap.
pub struct PinchArt {
    pub cloud: Vec<Tex>,
}
// Isolate the connected illustration, then restore enclosed details such
// as eyes, blush, glove creases and specular highlights from the original.
fn clean_cel(pic: &mut Pic, sheet: &Pic, cx: i32, cy: i32, ox: i32, oy: i32, gap: i32) {
    let (w, h) = (pic.width() as i32, pic.height() as i32);
    let mut mask = vec![false; (w * h) as usize];
    let index = |x: i32, y: i32| (y * w + x) as usize;
    for (inside, radius, seed) in [(true, gap, (ox, oy)), (false, 1, (0, 0))] {
        let mut stack = vec![seed];
        mask[index(seed.0, seed.1)] = true;
        while let Some((x, y)) = stack.pop() {
            for j in (y - radius).max(0)..=(y + radius).min(h - 1) {
                for i in (x - radius).max(0)..=(x + radius).min(w - 1) {
                    if !mask[index(i, j)] && (pic.get_pixel(i as u32, j as u32)[3] > 0) == inside {
                        mask[index(i, j)] = true;
                        stack.push((i, j));
                    }
                }
            }
        }
        for (x, y, p) in pic.enumerate_pixels_mut() {
            let k = index(x as i32, y as i32);
            if !mask[k] {
                *p = if inside {
                    Rgba([0; 4])
                } else {
                    *sheet.get_pixel((cx + x as i32 - ox) as u32, (cy + y as i32 - oy) as u32)
                };
            }
        }
        mask.fill(false);
    }
}
fn pinch_art(sheet: &Pic, kind: usize, add: &mut impl FnMut(Pic) -> Tex) -> PinchArt {
    let lychee = kind == 1;
    let snake = kind == 2;
    // Face centre, lowest glove pixel on each side, fruit centre, stem top.
    let mut cells = [
        (162, 197, 249, 280, 166, 274, 245),
        (438, 197, 253, 271, 438, 275, 246),
        (720, 197, 253, 273, 713, 275, 246),
        (989, 197, 247, 273, 988, 272, 242),
        (158, 437, 496, 512, 164, 523, 492),
        (432, 437, 507, 517, 438, 520, 490),
        (717, 437, 517, 508, 713, 525, 495),
        (989, 437, 503, 505, 988, 523, 493),
        (158, 681, 742, 742, 164, 763, 733),
        (438, 681, 734, 734, 438, 769, 740),
        (716, 681, 733, 733, 713, 768, 741),
        (988, 681, 723, 723, 989, 768, 739),
    ];
    let mut cloud = Vec::new();
    if lychee {
        for (cell, (x, y, top)) in cells.iter_mut().zip([
            (164, 276, 246),
            (438, 278, 249),
            (712, 278, 249),
            (987, 273, 243),
            (163, 524, 492),
            (438, 522, 491),
            (713, 526, 496),
            (988, 525, 495),
            (163, 765, 733),
            (438, 771, 741),
            (713, 770, 740),
            (988, 770, 739),
        ]) {
            (cell.4, cell.5, cell.6) = (x, y, top);
        }
        cells[9].2 = 755;
        cells[10].2 = 754;
        cells[11].2 = 737;
        cells[11].3 = 737;
    }
    if snake {
        // Pointed tip and centre of the scaled body. Keep both raised fists
        // inside their respective masks as the character changes sides.
        for (cell, (fx, fy, tip)) in cells.iter_mut().zip([
            (164, 275, 245),
            (438, 277, 249),
            (712, 277, 249),
            (987, 272, 242),
            (163, 523, 492),
            (438, 521, 492),
            (713, 525, 496),
            (988, 525, 495),
            (163, 764, 734),
            (439, 769, 740),
            (714, 767, 737),
            (988, 768, 738),
        ]) {
            (cell.4, cell.5, cell.6) = (fx, fy, tip);
        }
        cells[9].2 = 741;
        cells[9].3 = 741;
        cells[10].2 = 752;
        cells[11].2 = 736;
        cells[11].3 = 755;
    }
    let passion = kind == 3;
    if passion {
        cells = [
            (161, 198, 283, 283, 164, 261, 230),
            (437, 201, 286, 286, 437, 266, 236),
            (712, 198, 279, 279, 712, 283, 253),
            (987, 198, 277, 277, 987, 281, 251),
            (163, 439, 516, 516, 163, 524, 494),
            (437, 439, 518, 518, 437, 523, 492),
            (713, 439, 510, 510, 713, 527, 497),
            (987, 439, 506, 506, 987, 526, 497),
            (163, 683, 734, 734, 163, 765, 734),
            (437, 684, 735, 735, 438, 771, 741),
            (713, 684, 734, 734, 712, 768, 738),
            (988, 684, 734, 734, 987, 769, 738),
        ];
    }

    for (i, (cx, cy, left, right, fx, fy, stem)) in cells.into_iter().enumerate() {
        let mut cel = Pic::new(208, 150);
        for (x, y, c) in cel.enumerate_pixels_mut() {
            let u = x as i32 - 104;
            let v = y as i32 - 64;
            let (sx, sy) = (cx + u, cy + v);
            let low = if u < 25 { left } else { right };
            if passion {
                let p = *sheet.get_pixel(sx as u32, sy as u32);
                let [r, g, b, _] = p.0;
                // Preserve the two-hand overlap, including the fruit's face and stem.
                let cradle = i < 2
                    && ((sx - fx).pow(2) + (sy - fy).pow(2) < 420
                        || ((sx - fx).abs() < 7 && sy >= stem && sy < fy - 15 && g > b));
                let face = u.abs() < 42 && (-25..=26).contains(&v);
                let ink = r > 76
                    && g > if i >= 8 { 63 } else { 48 }
                    && b > 74
                    && r.saturating_sub(b) < 38
                    && g.saturating_sub(b) < 18;
                let sleeve = i >= 8
                    && (35..=65).contains(&u.abs())
                    && (10..=48).contains(&v)
                    && r > 97
                    && g > 55;
                if sy <= low
                    && v >= -57
                    && (v >= 15 || u.abs() < 76)
                    && (i < 2 || i >= 8 || v < 48 || u.abs() > 22)
                    && !(i == 2 && u > 55 && v > 73)
                    && (cradle
                        || face
                        || ink
                        || sleeve
                        || (i == 7
                            && (60..=70).contains(&u)
                            && (34..=46).contains(&v)
                            && r > 69
                            && b > 76))
                {
                    *c = p;
                }
                continue;
            }
            if sy > low
                || v < -58
                || (v < 10
                    && u.abs() > 70
                    && i != 11
                    && !(snake && i == 10)
                    && !(lychee && i == 10 && v > 0))
                || (v > 49 && u.abs() < 14 && (6..=8).contains(&i))
                || (i == 1 && u < -55 && v > 32)
                || (i == 1 && u > 25 && u < 55 && v > 55)
                || (i == 1 && u < -20 && v > 55)
                || (lychee && i == 10 && u > 66 && v < 9)
                || (lychee && i >= 9 && v > 50 && u.abs() < 25)
                || (snake && i >= 9 && u.abs() < 30 && v > 51)
                || (kind == 0 && i >= 9 && i < 11 && v > 55 && u.abs() > 55)
                || (kind == 0 && i == 10 && ((u.abs() > 54 && v > 41) || (u.abs() < 9 && v > 46)))
            {
                continue;
            }
            let p = sheet.get_pixel(sx as u32, sy as u32);
            let [r, g, b, _] = p.0;
            if lychee && i == 11 && u > 40 && v < 0 && g < 148 {
                continue;
            }
            // Keep the lavender arms while dropping the navy panel and gold FX.
            if (kind != 0
                && i == 2
                && (43..=61).contains(&u)
                && (20..=36).contains(&v)
                && r > 68
                && b > 85)
                || r > 90 && b > 105 && b as i32 - g as i32 > -10 && (b as i32 - r as i32) > -33
                || (u.abs() < 45 && (-26..30).contains(&v))
            {
                *c = *p;
            }
        }
        clean_cel(
            &mut cel,
            sheet,
            cx,
            cy,
            104,
            64,
            if passion { 2 } else { 4 },
        );
        // A narrow violet keyline unifies the transparent edge at game scale.
        let mut out = cel.clone();
        for (x, y, c) in out.enumerate_pixels_mut() {
            if c[3] == 0
                && x > 0
                && y > 0
                && x < 207
                && y < 149
                && [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                    .iter()
                    .any(|&(a, b)| cel.get_pixel(a, b)[3] > 0)
            {
                *c = Rgba([55, 33, 87, 235]);
            }
        }
        cloud.push(add(out));
    }
    PinchArt { cloud }
}
fn star_toss_art(sheet: &Pic, add: &mut impl FnMut(Pic) -> Tex) -> PinchArt {
    let mut cloud = Vec::new();

    let mut forehead = Pic::new(208, 164);
    let cells = [
        (163, 213, 163, 258),
        (438, 208, 438, 262),
        (713, 256, 714, 173),
        (988, 256, 988, 209),
        (163, 501, 163, 445),
        (438, 501, 438, 462),
        (713, 430, 713, 485),
        (988, 430, 988, 498),
        (163, 679, 163, 746),
        (438, 679, 438, 765),
        (713, 679, 714, 760),
        (988, 679, 988, 760),
    ];
    for (i, (cx, cy, fx, fy)) in cells.into_iter().enumerate() {
        let mut cel = Pic::new(208, 164);
        for (x, y, c) in cel.enumerate_pixels_mut() {
            let u = x as i32 - 104;
            let v = y as i32 - 74;
            let mut sx = cx + u;
            let mut sy = cy + v;
            if sy >= [294, 295, 305, 305, 550, 550, 493, 493, 735, 735, 735, 730][i] {
                continue;
            }
            // The printed star overlaps the cloud. Keep the gloves and
            // restore the exposed crown from the apex after filling holes.
            if i == 8 && v > 23 && u.abs() < 34 {
                sx = 438 + u;
            }
            if i == 6 && v > 19 && u.abs() < 32 {
                sx = 988 + u;
                sy = 430 + v;
            }
            if (2..=5).contains(&i) && v < -40 && u.abs() < 33 {
                continue;
            }
            if (6..=7).contains(&i) && v > 37 && u.abs() < 36 {
                continue;
            }
            if i >= 8 && v > 40 && u.abs() < 36 && i != 11 {
                continue;
            }
            let p = *sheet.get_pixel(sx as u32, sy as u32);
            let [r, g, b, _] = p.0;
            let glove = r > 83 && g > 57 && b > 95 && r.saturating_sub(b) < 22;
            let face = u.abs() < 34 && (-24..=15).contains(&v);
            let held = i < 2 && (sx - fx).abs() <= 30 && (sy - fy).abs() <= 30 && r > 118 && r > b;
            let cuff = (2..=5).contains(&i)
                && (42..=63).contains(&u.abs())
                && (-26..=-15).contains(&v)
                && r > 60
                && g > 44
                && b > 110;
            if glove || face || held || cuff {
                *c = p;
            }
        }
        clean_cel(
            &mut cel,
            sheet,
            if i == 8 { 438 } else { cx },
            cy,
            104,
            74,
            2,
        );
        if i == 6 {
            // clean_cel can reintroduce the embedded tip from panel seven.
            // Re-register the unobstructed lower edge after filling the holes.
            for y in 92..114 {
                for x in 78..131 {
                    let p = *sheet.get_pixel(988 + x - 104, 430 + y - 74);
                    cel.put_pixel(
                        x,
                        y,
                        if y <= 111 && p[2] > 130 && p[1] > 80 {
                            p
                        } else {
                            Rgba([0; 4])
                        },
                    );
                }
            }
        }
        if i == 2 {
            forehead = cel.clone();
        }
        if (3..=5).contains(&i) {
            // Hole filling above samples the original page, so composite the
            // unobstructed brow last, including the transparent space above.
            for y in 0..68 {
                for x in 65..144 {
                    let p = *forehead.get_pixel(x, y);
                    if x.abs_diff(104) < 22 || y < 45 || p[3] > 0 {
                        cel.put_pixel(x, y, p);
                    }
                }
            }
        }
        cloud.push(add(cel));
    }
    PinchArt { cloud }
}

// The roll starts in the gloves. Keep the overlapping fingers and the small
// antenna star in the first cel, then track the fruit independently.
fn mangosteen_art(sheet: &Pic, add: &mut impl FnMut(Pic) -> Tex) -> PinchArt {
    let mut cloud: Vec<Tex> = Vec::new();

    for (i, (cx, cy, bottom, fx, fy)) in [
        (163, 215, 296, 163, 264),
        (438, 197, 266, 438, 277),
        (713, 196, 266, 713, 277),
        (988, 193, 262, 988, 280),
        (163, 436, 506, 163, 520),
        (438, 436, 502, 438, 516),
        (713, 436, 517, 713, 519),
        (988, 436, 517, 988, 519),
        (163, 684, 764, 163, 765),
        (438, 684, 764, 438, 765),
        (714, 682, 753, 713, 765),
        (988, 682, 740, 988, 765),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cel = Pic::new(208, 164);
        for (x, y, c) in cel.enumerate_pixels_mut() {
            let u = x as i32 - 104;
            let v = y as i32 - 76;
            let (sx, sy) = (cx + u, cy + v);
            if sy > bottom
                || (i > 0 && v < -54)
                || (v < 10 && u.abs() > 71 && i != 10)
                || (i > 0 && v > 51 && u.abs() < 23)
                || (i == 9 && u > 55 && v < 21)
                || (i == 8 && u > 61 && v < 18)
                || (i == 5 && u > 46 && v > 60)
                || (i == 7 && u > 60 && v < 20)
                || (i == 10 && u > 57 && v > 26)
            {
                continue;
            }
            let p = *sheet.get_pixel(sx as u32, sy as u32);
            let [r, g, b, _] = p.0;
            let face = u.abs() < 39 && (-26..=25).contains(&v);
            let held = i == 0
                && ((sx - fx).pow(2) + (sy - fy).pow(2) < 540
                    || (u.abs() < 10 && (16..=40).contains(&v))
                    || ((14..=38).contains(&u) && v < -50 && r > 140));
            let ink = r > 85 && g > 59 && b > 100 && r.saturating_sub(b) < 22;
            if face || held || ink {
                *c = p;
            }
        }
        clean_cel(&mut cel, sheet, cx, cy, 104, 76, 2);
        // Reuse the unobstructed glove for the faster second sweep.
        // The printed motion arrows cross both the brow and wrist in panel 10.
        if i == 9 {
            cloud.push(cloud[7].clone());
        } else {
            cloud.push(add(cel));
        }
    }
    PinchArt { cloud }
}

// Keep the gloves, folded arms and cheek together to preserve the finger
// overlaps. The airborne fruit comes from the shared roster.
fn dragon_art(sheet: &Pic, add: &mut impl FnMut(Pic) -> Tex) -> PinchArt {
    let mut cloud = Vec::new();
    for (i, (cx, cy, bottom)) in [
        (163, 203, 282),
        (438, 196, 254),
        (713, 196, 253),
        (988, 196, 255),
        (163, 439, 495),
        (438, 446, 490),
        (713, 439, 497),
        (988, 439, 505),
        (161, 691, 754),
        (432, 694, 761),
        (707, 697, 764),
        (980, 700, 767),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cel = Pic::new(232, 160);
        for (x, y, c) in cel.enumerate_pixels_mut() {
            let u = x as i32 - 116;
            let v = y as i32 - 72;
            let (sx, sy) = (cx + u, cy + v);
            if sy > bottom
                || v < -58
                || (i != 5 && u.abs() > 94)
                || (i != 5 && v < 14 && u.abs() > 70)
                || (i > 0 && i <= 6 && v > 47 && u.abs() < 21)
                || (i >= 7 && u > 31 && v > 52)
                || (i >= 8 && u > 56 && v < -23)
                || (i == 11 && u > 42 && v < -28)
                || (i == 5 && v < -31 && u.abs() > 66)
            {
                continue;
            }
            let p = *sheet.get_pixel(sx as u32, sy as u32);
            let [r, g, b, _] = p.0;
            let face = u.abs() < 37 && (-25..=28).contains(&v);
            let held = i == 0
                && (-21..=37).contains(&u)
                && (20..=71).contains(&v)
                && (r > b || g > b || (u.abs() < 15 && v > 33));
            let ink = if i == 11 {
                b > 136 && b > r && g > 77 || g > 145 && b > 156
            } else {
                r > 82 && g > 64 && b > 106 && r.saturating_sub(b) < 16
            };
            if face || held || ink {
                *c = p;
            }
        }
        clean_cel(&mut cel, sheet, cx, cy, 116, 72, 2);
        cloud.push(add(cel));
    }
    PinchArt { cloud }
}

// The cradle includes both overlapping gloves.
fn mango_art(sheet: &Pic, add: &mut impl FnMut(Pic) -> Tex) -> PinchArt {
    let mut cloud = Vec::new();
    for (i, (cx, cy, bottom)) in [
        (163, 211, 282),
        (432, 200, 282),
        (713, 197, 257),
        (988, 197, 257),
        (163, 440, 498),
        (438, 444, 490),
        (713, 441, 497),
        (988, 444, 504),
        (162, 689, 748),
        (438, 700, 752),
        (713, 690, 753),
        (988, 691, 742),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cel = Pic::new(216, 160);
        for (x, y, c) in cel.enumerate_pixels_mut() {
            let u = x as i32 - 108;
            let v = y as i32 - 72;
            let (sx, sy) = (cx + u, cy + v);
            if sy > bottom
                || v < -61
                || (i > 0 && u.abs() < 24 && v > 55)
                || (i == 1 && u > 64 && v < 29)
                || (i >= 8 && u > 44 && v < -38)
                || (i == 8 && u > 58 && v < -12)
                || (i == 5 && u > 47 && v > 34)
                || (i == 7 && u < -63 && v > 24)
                || (i == 10 && u < -48 && v > 33)
                || (i == 11 && u < -59 && v > 24)
            {
                continue;
            }
            let p = *sheet.get_pixel(sx as u32, sy as u32);
            let [r, g, b, _] = p.0;
            let face = u.abs() < 36 && (-23..=27).contains(&v);
            let held = i == 0
                && (-18..=40).contains(&u)
                && (19..=64).contains(&v)
                && (r > b || g > b || (u.abs() < 17 && v > 30));
            let ink = r > 83 && g > 61 && b > 103 && r.saturating_sub(b) < 20;
            if face || held || ink {
                *c = p;
            }
        }
        clean_cel(&mut cel, sheet, cx, cy, 108, 72, 2);
        cloud.push(add(cel));
    }
    PinchArt { cloud }
}

// The gloves wrap around the fruit in the cradle. Use the clear side view
// from the descent once the fruit leaves the hands.
fn papaya_art(sheet: &Pic, add: &mut impl FnMut(Pic) -> Tex) -> PinchArt {
    let mut cloud = Vec::new();
    for (i, (cx, cy, bottom)) in [
        (163, 200, 281),
        (438, 196, 272),
        (713, 197, 252),
        (988, 197, 256),
        (163, 439, 507),
        (438, 437, 485),
        (713, 441, 504),
        (988, 440, 517),
        (161, 693, 765),
        (436, 691, 765),
        (707, 695, 765),
        (987, 693, 753),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cel = Pic::new(216, 162);
        for (x, y, c) in cel.enumerate_pixels_mut() {
            let u = x as i32 - 108;
            let v = y as i32 - 74;
            let (sx, sy) = (cx + u, cy + v);
            if sy > bottom
                || v < -64
                || (i > 0 && v > 51 && u.abs() < 38)
                || (i >= 7 && u > 68 && v < -12)
                || (i >= 7 && u > 46 && v < -39)
                || (i == 11 && u < -62 && v < -26)
                || (i == 10 && u > 33 && v > 51)
                || (i == 5 && v > 35 && u.abs() > 45)
            {
                continue;
            }
            let p = *sheet.get_pixel(sx as u32, sy as u32);
            let [r, g, b, _] = p.0;
            let face = u.abs() < 40 && (-26..=26).contains(&v);
            let held = i == 0
                && (-23..=49).contains(&u)
                && (16..=79).contains(&v)
                && (r > b || g > b || (u.abs() < 16 && v > 32));
            let ink = r > 84 && g > 62 && b > 101 && r.saturating_sub(b) < 17;
            if face || held || ink {
                *c = p;
            }
        }
        clean_cel(&mut cel, sheet, cx, cy, 108, 74, 2);
        // Use the underside of panel three before its printed trails begin.
        if matches!(i, 1 | 3 | 5) {
            for y in 100..133 {
                for x in 66..151 {
                    let u = x as i32 - 108;
                    let v = y as i32 - 74;
                    let p = *sheet.get_pixel((713 + u) as u32, (197 + v) as u32);
                    let [r, g, b, _] = p.0;
                    cel.put_pixel(
                        x,
                        y,
                        if r > 86 && g > 66 && b > 104 && v < 47 {
                            p
                        } else {
                            Rgba([0; 4])
                        },
                    );
                }
            }
        }
        // Discard isolated flecks below the contour without cropping the lobes.
        if (1..=5).contains(&i) {
            for x in 66..151 {
                let mut outside = false;
                for y in 99..134 {
                    let pixel = cel.get_pixel_mut(x, y);
                    outside |= pixel[3] == 0;
                    if outside {
                        *pixel = Rgba([0; 4]);
                    }
                }
            }
        }
        cloud.push(add(cel));
    }
    PinchArt { cloud }
}

// The first pose keeps the fingers over the rind. Rotate the unobstructed
// resting fruit around the centre of the rind once the gloves open.
fn jackfruit_art(sheet: &Pic, add: &mut impl FnMut(Pic) -> Tex) -> PinchArt {
    let mut cloud = Vec::new();
    for (i, (cx, cy, bottom)) in [
        (163, 199, 298),
        (438, 183, 252),
        (713, 179, 222),
        (988, 179, 222),
        (163, 421, 466),
        (438, 420, 462),
        (713, 425, 491),
        (988, 429, 494),
        (163, 675, 735),
        (438, 677, 739),
        (713, 688, 751),
        (988, 690, 724),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cel = Pic::new(184, 172);
        for (x, y, c) in cel.enumerate_pixels_mut() {
            let u = x as i32 - 92;
            let v = y as i32 - 66;
            let (sx, sy) = (cx + u, cy + v);
            if sy > bottom
                || v < -52
                || (i > 0 && v > 42 && u.abs() < 29)
                || (i >= 6 && u > 50 && v < -11)
                || (i == 10 && u < -42 && v < -8)
                || (i == 1 && u > 64 && v > 16)
                || (i == 5 && v < -10 && u.abs() > 49)
                || (i == 11 && v < -30 && u.abs() > 34)
            {
                continue;
            }
            let p = *sheet.get_pixel(sx as u32, sy as u32);
            let [r, g, b, _] = p.0;
            let face = u.abs() < 32 && (-23..=20).contains(&v);
            let held = i == 0
                && (-39..=45).contains(&u)
                && (14..=97).contains(&v)
                && (g > b && g > 60 || (u.abs() < 26 && (32..=79).contains(&v)));
            let ink = r > 84 && g > 62 && b > 102 && r.saturating_sub(b) < 19;
            if face || held || ink {
                *c = p;
            }
        }
        clean_cel(&mut cel, sheet, cx, cy, 92, 66, 2);
        cloud.push(add(cel));
    }
    PinchArt { cloud }
}

// A bare torso for articulated frames. Use the outstretched pose, where
// neither glove overlaps the cheeks. Register the other expressions by eye line.
fn acting_faces(poses: &[PinchArt], images: &mut Assets<Image>) -> Vec<Vec<Tex>> {
    let pixels = |h: &Tex| {
        images
            .get(h)
            .unwrap()
            .clone()
            .try_into_dynamic()
            .unwrap()
            .into_rgba8()
    };
    let raw = pixels(&poses[0].cloud[7]);
    let mut body = cut(&raw, 38, 10, 140, 108);
    for (x, y, p) in body.enumerate_pixels_mut() {
        let d = (x as f32 - 70.).abs();
        if y >= 49 && d > 27. && (d > 35. || p[3] > 0) {
            let r = vec2(d - 35., y as f32 - 60.).length();
            let u = ((r - 17.) / 12.).clamp(0., 1.);
            let fill = [237. - 49. * u, 205. - 31. * u, 249., 255.];
            let mix = ((y as f32 - 49.) / 6.).clamp(0., 1.) * ((d - 27.) / 11.).clamp(0., 1.);
            for n in 0..3 {
                p[n] = (p[n] as f32 * (1. - mix) + fill[n] * mix) as u8;
            }
            if d > 35. {
                p[3] = ((p[3] as f32 * (1. - mix) + 255. * mix) * (30.5 - r).clamp(0., 1.)) as u8;
            }
        }
    }
    // Clear the reference eyes beneath the moving face. Otherwise a wink
    // or a sideways glance leaves the outside edge of the old pupil visible.
    let mut blank = body.clone();
    for (x, y, p) in blank.enumerate_pixels_mut() {
        let d = (x as f32 - 70.).abs();
        let v = y as f32 - 54.;
        let fade = ((44. - d) / 8.).clamp(0., 1.) * ((30. - v.abs()) / 8.).clamp(0., 1.);
        let shade = (v + 24.) / 48.;
        let fill = [248. - 19. * shade, 228. - 32. * shade, 253. - 6. * shade];
        for n in 0..3 {
            p[n] = (p[n] as f32 * (1. - fade) + fill[n] * fade).round() as u8;
        }
    }
    let mut all = Vec::new();
    for (k, set) in poses.iter().enumerate() {
        let mut frames = Vec::new();
        for i in 0..12 {
            // Skip embedded gloves, fruit tips and the binoculars over the eyes.
            let safe = match (k, i) {
                (0, 9..=10) | (3, 8..=11) => 7,
                (5, 7..=9) | (6, 7..=11) => 5,
                (9, 6) => 7,
                (9, 0) => 1,
                _ => i,
            };
            if k == 4 && i != 11 || (3..9).contains(&k) && i == 0 || k == 9 && i == 11 {
                frames.push(body.clone());
                continue;
            }
            let src = pixels(&set.cloud[safe]);
            let mut face = blank.clone();
            let cy = src.height() as i32 / 2 - [10, 10, 10, 10, 8, 6, 8, 8, 7, 20][k];
            for (x, y, p) in face.enumerate_pixels_mut() {
                let u = x as i32 - 70;
                let v = y as i32 - 54;
                // For the brow wipe the moving fingers sit just outside the
                // eyes. Sample only the expression, never the printed hand.
                let (half, top) = if k == 1 && i >= 9 {
                    (if i == 9 && u > 0 && v >= 4 { 18. } else { 31. }, 24.)
                } else if k == 8 && i >= 7 {
                    (31., 13.)
                } else {
                    (39., 26.)
                };
                let d = vec2(u as f32 / half, v as f32 / if v < 0 { top } else { 26. });
                let edge = ((1. - d.abs().powf(4.).element_sum()) * 1.7).clamp(0., 1.);
                if edge > 0. {
                    let sample = |d: i32| {
                        if k == 9 {
                            (d as f32 * 0.84).round() as i32
                        } else {
                            d
                        }
                    };
                    let q = src.get_pixel(
                        (src.width() as i32 / 2 + sample(u)) as u32,
                        (cy + sample(v)) as u32,
                    );
                    let edge = edge * q[3] as f32 / 255.;
                    for n in 0..3 {
                        p[n] = (p[n] as f32 * (1. - edge) + q[n] as f32 * edge) as u8;
                    }
                }
            }
            frames.push(face);
        }
        all.push(frames);
    }
    all.into_iter()
        .map(|row| {
            row.into_iter()
                .map(|p| images.add(Image::from_dynamic(p.into(), true, default())))
                .collect()
        })
        .collect()
}

// Median of the central crown avoids motion ticks, stars and raised gloves.
fn crest(image: &Image) -> f32 {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let data = image.data.as_ref().unwrap();
    let mut heights = [0; 13];
    for (j, v) in heights.iter_mut().enumerate() {
        let x = w / 2 + j * 2 - 12;
        *v = (0..h / 2)
            .find(|&y| {
                [0, 2, 5].iter().all(|dy| {
                    let p = &data[((y + dy) * w + x) * 4..];
                    p[3] > 160 && p[1] > 145 && p[2] > 180
                })
            })
            .unwrap_or(h / 2);
    }
    heights.sort_unstable();
    heights[6] as f32 - h as f32 * 0.5
}

// Grade neutral and blue-violet tones by luminance. Leave the fruit, gold
// stars, blush and mouths in their original pigments, even in a baked cradle.
fn cloud_color(p: &mut [u8]) {
    let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
    if p[3] == 0 {
        return;
    }
    // Feather the boundary at warm highlights so a cream tint cannot
    // punch yellow holes through a lilac cheek.
    let amount = ((75. - (r.max(g) - b)) / 39.).clamp(0., 1.);
    let amount = if r > g && r > b {
        amount * ((65. - (r - g)) / 29.).clamp(0., 1.)
    } else {
        amount
    };
    let light = (r * 0.3 + g * 0.55 + b * 0.15).clamp(0., 255.);
    let ramp = [
        (0., [23., 11., 42.]),
        (55., [66., 39., 96.]),
        (128., [137., 106., 183.]),
        (184., [192., 163., 235.]),
        (211., [227., 198., 250.]),
        (232., [243., 226., 255.]),
        (255., [255., 255., 255.]),
    ];
    let i = ramp
        .partition_point(|(l, _)| *l < light)
        .clamp(1, ramp.len() - 1);
    let (lo, a) = ramp[i - 1];
    let (hi, b) = ramp[i];
    for n in 0..3 {
        let graded = a[n] + (b[n] - a[n]) * (light - lo) / (hi - lo);
        p[n] = (p[n] as f32 * (1. - amount) + graded * amount).round() as u8;
    }
}

#[cfg(test)]
#[test]
fn common_cloud_palette_keeps_accents_and_alpha() {
    for mut color in [
        [246, 172, 33, 255],
        [236, 106, 140, 220],
        [120, 165, 24, 255],
        [255, 255, 255, 0],
    ] {
        let original = color;
        cloud_color(&mut color);
        assert_eq!(color, original);
    }
    for mut color in [
        [235, 230, 220, 210],
        [242, 217, 254, 210],
        [225, 226, 252, 210],
    ] {
        cloud_color(&mut color);
        assert!(color[2] >= color[0] && color[0] > color[1]);
        assert_eq!(color[3], 210);
    }
}

// The fingers, cuff and knuckle highlights move together. Isolate the
// painted hands after grading, in the same 240x180 grid as the pose keys.
fn painted_hands(poses: &[PinchArt], images: &mut Assets<Image>) -> Vec<Tex> {
    let mut hand = |k: usize, i: usize, x: i32, y: i32, line: &[(i32, i32)]| {
        let raw = images
            .get(&poses[k].cloud[i])
            .unwrap()
            .clone()
            .try_into_dynamic()
            .unwrap()
            .into_rgba8();
        let mut tile = Pic::from_fn(48, 48, |u, v| {
            let a = x + u as i32 - 24 - 120 + raw.width() as i32 / 2;
            let b = y + v as i32 - 24 - 90 + raw.height() as i32 / 2;
            raw.get_pixel_checked(a as u32, b as u32)
                .copied()
                .unwrap_or(Rgba([0; 4]))
        });
        polygon(&mut tile, line, x - 24, y - 24);
        images.add(Image::from_dynamic(tile.into(), true, default()))
    };
    vec![
        hand(
            0,
            7,
            41,
            122,
            &[(19, 100), (47, 100), (58, 112), (59, 145), (19, 145)],
        ),
        hand(
            0,
            8,
            48,
            121,
            &[(26, 102), (56, 102), (65, 111), (65, 142), (26, 142)],
        ),
        hand(
            0,
            11,
            43,
            60,
            &[(21, 38), (65, 38), (60, 69), (49, 81), (21, 81)],
        ),
        hand(
            2,
            11,
            45,
            71,
            &[(26, 50), (63, 50), (61, 81), (49, 92), (26, 92)],
        ),
        hand(
            4,
            2,
            66,
            42,
            &[(46, 20), (85, 20), (85, 54), (67, 64), (46, 64)],
        ),
        hand(
            0,
            0,
            103,
            119,
            &[
                (79, 112),
                (86, 106),
                (103, 103),
                (117, 106),
                (128, 116),
                (128, 135),
                (79, 135),
            ],
        ),
        // Curled fingers from the star cradle. Trace the gap between the
        // thumb and fingertips so the actual fruit shows through.
        hand(
            4,
            0,
            95,
            143,
            &[
                (74, 132),
                (85, 125),
                (91, 129),
                (102, 127),
                (105, 130),
                (104, 135),
                (98, 139),
                (101, 143),
                (111, 144),
                (115, 148),
                (115, 157),
                (99, 163),
                (80, 151),
            ],
        ),
        // Upright clapping palm from the water apple reaction.
        hand(
            0,
            9,
            96,
            112,
            &[
                (83, 104),
                (84, 99),
                (88, 98),
                (89, 93),
                (95, 91),
                (101, 94),
                (102, 102),
                (106, 100),
                (111, 102),
                (111, 108),
                (108, 113),
                (107, 124),
                (98, 133),
                (88, 131),
                (84, 120),
                (86, 116),
            ],
        ),
        hand(
            8,
            7,
            78,
            67,
            &[
                (58, 73),
                (65, 61),
                (84, 49),
                (96, 51),
                (98, 56),
                (91, 68),
                (99, 68),
                (99, 74),
                (87, 78),
                (76, 80),
                (69, 85),
                (62, 83),
            ],
        ),
        hand(
            8,
            11,
            173,
            125,
            &[
                (158, 119),
                (164, 116),
                (163, 108),
                (169, 106),
                (180, 115),
                (187, 119),
                (187, 130),
                (178, 141),
                (167, 143),
                (158, 134),
            ],
        ),
        // Relaxed right wrist, two-handed push, heavy cradle and loose pinch.
        hand(
            0,
            0,
            192,
            140,
            &[
                (170, 133),
                (180, 119),
                (194, 118),
                (212, 130),
                (211, 163),
                (170, 163),
            ],
        ),
        hand(
            6,
            1,
            77,
            118,
            &[
                (54, 107),
                (60, 96),
                (79, 96),
                (86, 109),
                (95, 107),
                (99, 114),
                (90, 125),
                (91, 138),
                (71, 141),
                (54, 123),
            ],
        ),
        hand(
            9,
            0,
            96,
            129,
            &[
                (79, 121),
                (86, 114),
                (95, 116),
                (108, 113),
                (109, 119),
                (101, 124),
                (113, 129),
                (112, 134),
                (109, 135),
                (111, 140),
                (104, 143),
                (102, 147),
                (91, 143),
                (80, 130),
            ],
        ),
        hand(
            0,
            5,
            90,
            129,
            &[
                (69, 130),
                (77, 115),
                (91, 116),
                (105, 108),
                (111, 114),
                (102, 126),
                (112, 144),
                (108, 150),
                (78, 149),
            ],
        ),
        // The heavy side of a fist faces down on the return stroke.
        hand(
            2,
            11,
            182,
            135,
            &[
                (166, 123),
                (174, 118),
                (185, 118),
                (199, 131),
                (199, 153),
                (166, 153),
            ],
        ),
        hand(
            7,
            6,
            66,
            123,
            &[
                (53, 116),
                (59, 110),
                (72, 111),
                (80, 119),
                (80, 137),
                (56, 137),
            ],
        ),
        hand(
            1,
            9,
            153,
            108,
            &[
                (135, 102),
                (138, 93),
                (146, 88),
                (159, 98),
                (166, 92),
                (171, 94),
                (167, 112),
                (168, 121),
                (156, 127),
                (146, 121),
            ],
        ),
        hand(
            1,
            10,
            189,
            104,
            &[
                (166, 105),
                (173, 96),
                (183, 91),
                (191, 86),
                (197, 89),
                (194, 96),
                (211, 101),
                (212, 119),
                (184, 121),
                (170, 118),
            ],
        ),
        hand(
            1,
            11,
            84,
            103,
            &[
                (68, 90),
                (74, 85),
                (85, 86),
                (90, 99),
                (99, 106),
                (98, 120),
                (86, 122),
                (74, 112),
            ],
        ),
    ]
}
#[cfg(test)]
#[test]
fn logo_layers() {
    let mut app = App::new();
    app.init_resource::<Assets<Image>>()
        .add_systems(Startup, setup);
    app.update();
    let art = app.world().resource::<Art>();
    assert_eq!(art.logo.len(), 14);
    for p in &art.logo {
        let textures = app.world().resource::<Assets<Image>>();
        for handle in [&p.face, &p.border, &p.gloss] {
            assert_eq!(
                textures.get(handle).unwrap().size().as_vec2(),
                p.size * LOGO_SCALE
            );
        }
        assert!(p.size.y > 46. && p.size.x < 155.);
    }
}
