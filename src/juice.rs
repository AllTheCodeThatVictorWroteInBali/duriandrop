use super::*;
impl Canvas<'_> {
    pub(super) fn foliage(&mut self, id: usize, t: f32, wind: f32) {
        if !matches!(id, 0..=4 | 7) {
            return;
        }
        let mut n = 0.;
        let mut leaf =
            |root: Vec2, angle: f32, w: f32, h: f32, wide: bool, hue: u32, alpha: f32| {
                n += 1.;
                let sway = if self.clock.is_some() {
                    (t * (0.92 + (n * 2.35) % 0.65) + n * 1.7).sin() * 0.048
                        + (t * 2.4 + n * 0.72).sin() * (0.014 + wind * 0.08)
                } else {
                    0.
                };
                let rot = angle + sway;
                let pos = root + Vec2::from_angle(-rot).rotate(vec2(0., -h * 0.5));
                let mut s = Sprite::from_image(self.art.blades[wide as usize].clone());
                s.color = color(hue, alpha);
                self.put(s, pos.x, pos.y, w, h, rot);
            };
        for side in [-1., 1.] {
            let point = |x, y| vec2(if side < 0. { x } else { 720. - x }, y);
            let width = if id == 3 {
                0.84
            } else if id == 4 {
                0.91
            } else {
                1.
            };
            let base = point(9., 582.);
            leaf(base, side * 0.19, 76., 108., true, 0x564788, 0.86);
            leaf(
                point(48., 581.),
                side * 1.14,
                69. * width,
                92. * width,
                true,
                0x70539d,
                0.85,
            );
            leaf(
                point(88. * width, 581.),
                side * 0.64,
                56. * width,
                55. * width,
                true,
                0x67418e,
                0.9,
            );
            for i in 0..9 {
                let u = i as f32 / 9.;
                let stem = point(26. + u * 43., 581. - u * 76.);
                leaf(
                    stem,
                    side * (1.48 - u * 0.85),
                    11.,
                    47. - u * 14.,
                    false,
                    0x418cae,
                    0.67,
                );
                leaf(
                    stem,
                    side * (-0.46 + u * 0.55),
                    11.,
                    46. - u * 14.,
                    false,
                    0x637cb0,
                    0.7,
                );
            }
            leaf(
                point(26., 582.),
                side * 0.51,
                4.,
                108.,
                false,
                0x5891b0,
                0.62,
            );
            if id == 0 {
                leaf(point(0., 0.), side * 1.35, 82., 151., true, 0x473574, 0.94);
                for j in 0..8 {
                    let u = j as f32 / 8.;
                    leaf(
                        point(u * 24., 18. + 98. * u),
                        side * (2.3 + u * 0.47),
                        15.,
                        50.,
                        false,
                        0x41326c,
                        0.88,
                    );
                }
                leaf(point(1., 0.), side * 2.4, 113., 117., true, 0x406896, 0.9);
            }
        }
        leaf(vec2(88., 439.), -2.33, 15., 29., false, 0x7961ac, 0.55);
        if id != 2 {
            leaf(vec2(657., 305.), -0.8, 18., 35., false, 0x775aab, 0.51);
        }
    }
}

pub(super) const POP: [u32; 6] = [0xff80b4, 0xffb949, 0xffef82, 0x97ffbf, AQUA, 0xc59aff];
fn decay(u: f32) -> f32 {
    (1. - u).clamp(0., 1.).powi(2)
}
pub(super) fn power(g: &Game) -> f32 {
    g.fx.iter()
        .map(|f| decay(f.age / 0.74) * (f.combo as f32 / 4. + f.k as f32 / 10.))
        .fold(0., f32::max)
        .min(1.)
}
pub(super) fn roll(g: &Game) -> (u32, f32) {
    let mut due = 0.;
    let mut kick: f32 = 0.;
    for f in &g.fx {
        let u = ease((f.age - 0.46) / 0.31);
        due += f.points as f32 * (1. - u);
        kick = kick.max((u * std::f32::consts::PI).sin());
    }
    (g.score.saturating_sub(due.round() as u32), kick)
}
pub(super) fn weight(g: &Game) -> f32 {
    g.impacts
        .iter()
        .map(|f| decay(f.age / 0.44) * (f.age * 32.).sin() * (f.k as f32 / 10.).powi(2))
        .sum::<f32>()
        .clamp(-1., 1.)
}
pub(super) fn pressure(g: &Game) -> f32 {
    let highest = g
        .balls
        .iter()
        .filter(|b| !b.dropped && b.age > 0.28)
        .map(|b| b.p.y - R[b.k])
        .fold(650., f32::min);
    ease((373. - highest) / 115.).max((g.danger / 1.7).min(1.))
}
pub(super) fn attraction(g: &Game, b: &Ball) -> Vec2 {
    g.balls
        .iter()
        .filter(|a| a.k == b.k && a.id != b.id)
        .map(|a| {
            let d = a.p - b.p;
            let gap = d.length() - 2. * R[b.k];
            let close = (a.v - b.v).dot(-d.normalize_or_zero());
            d.normalize_or_zero() * ease(1. - gap / 48.) * ease(close / 90.)
        })
        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .unwrap_or_default()
}
pub(super) fn wobble(g: &Game, b: &Ball) -> f32 {
    g.impacts
        .iter()
        .map(|f| {
            let distance = b.p.distance(f.p);
            let u = (f.age - distance / 850.).max(0.);
            (u * 36.).sin() * decay(u / 0.46) * decay(distance / 260.) * (0.5 + 0.14 * f.k as f32)
        })
        .sum::<f32>()
        .clamp(-1., 1.)
}
impl Canvas<'_> {
    pub(super) fn glass(&mut self, id: usize, bend: f32) {
        let tex = &self.art.bg[id];
        // Stretch below the lip, then compress the floor reflection by the
        // same amount. The scoreboard and next-fruit panel stay stationary.
        let (x, r) = if id == 7 { (139., 581.) } else { (170., 550.) };
        for (left, top, right, bottom, dy, db) in [
            (0., 0., x, 720., 0., 0.),
            (r, 0., 720., 720., 0., 0.),
            (x, 0., r, 265., 0., 0.),
            (x, 265., r, 645., 0., bend),
            (x, 645., r, 678., bend, 0.),
            (x, 678., r, 720., 0., 0.),
        ] {
            let mut s = Sprite::from_image(tex.clone());
            s.rect = Some(Rect::new(left, top, right, bottom));
            self.put(
                s,
                (left + right) / 2.,
                (top + bottom + dy + db) / 2.,
                right - left,
                bottom - top + db - dy,
                0.,
            );
        }
    }
    fn ripple(&mut self, p: Vec2, d: f32, ratio: f32, hue: u32, opacity: f32) {
        let mut s = Sprite::from_image(self.art.ring.clone());
        s.color = color(hue, opacity);
        self.put(s, p.x, p.y, d, d * ratio, 0.);
    }
    fn shout(&mut self, label: &str, y: f32, size: f32, t: f32, hue: u32) {
        let size = size * ease(t / 0.09) * ease((1.22 - t) / 0.22);
        if size < 1. {
            return;
        }
        let begin = self.items.len();
        self.text(label, 360., y, size, hue);
        let letters = self.items.split_off(begin);
        for (i, (mut s, tr)) in letters.into_iter().enumerate() {
            let u = (t - i as f32 * 0.018).max(0.);
            let pop = (u * 26.).sin() * decay(u / 0.55);
            let h = s.custom_size.unwrap().x * (1. + 0.21 * pop);
            let x = 360. + tr.translation.x;
            let y = y - 10. * pop;
            let mut shade = s.clone();
            shade.color = color(0x30123e, 1.);
            for (dx, dy) in [(-2., 0.), (2., 0.), (0., -2.), (0., 3.)] {
                self.put(shade.clone(), x + dx, y + dy, h, h, pop * 0.14);
            }
            if (u - 0.41).abs() < 0.057 {
                s.color = color(WHITE, 1.);
            }
            self.put(s, x, y, h, h, pop * 0.14);
        }
    }
    fn firework(&mut self, p: Vec2, u: f32, n: usize) {
        if !(0.0..1.).contains(&u) {
            return;
        }
        for j in 0..15 {
            let dir = Vec2::from_angle(j as f32 * 2.4 + n as f32);
            let end = p + dir * (u.sqrt() * [79., 53., 93.][j % 3]) + Vec2::Y * u * u * 40.;
            self.gleam(end, 13. * (1. - u), POP[(n + j) % 6], u * 3.);
        }
    }
    pub(super) fn effects(&mut self, g: &Game, hud: f32, risk: f32, active: bool) {
        let t = self.clock.unwrap_or_default();
        let w = g.width();
        if risk > 0.1 || g.danger > 0. {
            let hue = if g.danger > 0.65 { 0xff4060 } else { 0xff953a };
            let glow = if active {
                0.74 + 0.22 * (t * (6. + risk * 5.)).sin()
            } else {
                1.
            };
            self.boxy(360., 270., w * 2., 9., hue, 0.22 * risk);
            self.boxy(360., 270., w * 2., 3., hue, glow * risk.max(0.35));
            if g.danger > 0. {
                self.text("MERGE QUICK!", 360., 289., 17., GOLD);
            }
        }
        if active {
            for f in &g.impacts {
                let u = f.age / 0.72;
                let size = R[f.k] * 2. + (65. + 12. * f.k as f32) * u.sqrt();
                self.ripple(f.p, size, 0.29, POP[f.k % 6], decay(u));
                for i in 0..(5 + f.k) {
                    let a = i as f32 * 2.4;
                    let pos = f.p
                        + vec2(
                            a.cos() * size * 0.52,
                            -a.sin().abs() * size * 0.48 + u * 50.,
                        );
                    self.sparkle(
                        pos.x,
                        pos.y,
                        12. * decay(u),
                        if i % 2 == 0 { GOLD } else { WHITE },
                        a + t,
                    );
                }
            }
        }
        for f in &g.fx {
            let u = f.age / 0.85;
            let hue = POP[f.k % 6];
            if active {
                let (x, y) = if f.k == 10 { (616, 95) } else { WHEEL[f.k] };
                self.glow(vec2(x as f32, y as f32), 96., GOLD, decay(f.age / 0.92));
                self.ripple(
                    vec2(x as f32, y as f32),
                    34. + u.min(1.) * 34.,
                    0.88,
                    GOLD,
                    decay(u),
                );
                if f.k >= 4 {
                    self.ripple(f.p, (50. + R[f.k] * 2.8) * u.sqrt(), 0.85, hue, decay(u));
                }
                if f.k >= 9 {
                    self.glow(f.p, 480., GOLD, decay(f.age / 0.57));
                }
                if f.combo >= 5 {
                    for side in [-1., 1.] {
                        self.boxy(
                            360. + side * (w + 6.),
                            452.,
                            8.,
                            382.,
                            AQUA,
                            decay(f.age / 1.6),
                        );
                        for j in 0..5 {
                            let v = (f.age * 1.4 - j as f32 * 0.17).clamp(0., 1.);
                            let p = vec2(360. + side * (w + 30. + j as f32 * 17.), 525. - v * 495.);
                            self.gleam(p, 22. * (1. - v), GOLD, t);
                            self.boxy(p.x, p.y + 22., 2., 43., GOLD, 0.7 * decay(v));
                        }
                    }
                }
                if f.k == 10 {
                    for j in 0..6 {
                        self.firework(
                            vec2(
                                if j % 2 == 0 { 109. } else { 610. },
                                [146., 340., 495.][j / 2],
                            ),
                            (f.age - j as f32 * 0.14) / 0.89,
                            j,
                        );
                    }
                    let p = vec2(
                        360.,
                        (if risk > 0.5 { 362. } else { 321. }) - 3. * (f.age * 7.).sin(),
                    );
                    let mut crown = Sprite::from_image(self.art.crown.clone());
                    crown.color = color(WHITE, ease((1.22 - f.age) * 5.));
                    self.put(crown, p.x, p.y, 59., 42., 0.1 * (t * 6.).sin());
                }
                if u < 1. {
                    for i in 0..(12 + f.k * 2) {
                        let angle = i as f32 * 2.4;
                        let radius = (21. + R[f.k] + (i % 5) as f32 * 13.) * u.sqrt();
                        let p = f.p + Vec2::from_angle(angle) * radius + Vec2::Y * u * u * 45.;
                        let tint = if f.combo >= 3 {
                            POP[i % 6]
                        } else if f.combo == 2 {
                            POP[0]
                        } else {
                            [hue, GOLD, WHITE][i % 3]
                        };
                        if (f.k >= 7 || f.combo >= 4) && i % 2 == 1 {
                            self.put(
                                Sprite::from_color(color(tint, 1. - u), Vec2::ONE),
                                p.x,
                                p.y,
                                4.,
                                11.,
                                angle + t * 9.,
                            );
                        } else {
                            self.sparkle(p.x, p.y, (1. - u) * 16., tint, angle + t * 4.);
                        }
                    }
                }
            }
            if u < 1. {
                let path = if active {
                    ease((f.age - 0.23) / 0.43)
                } else {
                    0.
                };
                let mut p = f.p.lerp(vec2(hud, 246.), path);
                p.y -= (32. + 80. * (path * std::f32::consts::PI).sin()) * (1. - path);
                let size = 24. * (1. - ease((f.age - 0.59) / 0.17));
                if size > 1. {
                    for j in [2., 0.] {
                        self.text(
                            &format!("+{}", f.points),
                            p.x,
                            p.y + j,
                            size,
                            if j > 0. { 0x401542 } else { GOLD },
                        );
                    }
                }
            }
        }
        if let Some(f) =
            g.fx.iter()
                .rev()
                .find(|f| f.age < 1.22 && (f.combo > 1 || f.k >= 9 || f.rescue))
        {
            let (label, hue) = if f.rescue {
                ("PHEW!", AQUA)
            } else if f.k == 10 {
                ("KING DURIAN!", GOLD)
            } else if f.combo >= 5 {
                ("FRUIT FRENZY!", GOLD)
            } else if f.combo == 4 {
                ("AMAZING!", AQUA)
            } else if f.combo == 3 {
                ("JUICY!", 0xffce55)
            } else if f.combo == 2 {
                ("SWEET!", 0xff92ce)
            } else {
                ("JACKFRUIT!", GOLD)
            };
            let text = if f.combo > 1 {
                format!("{}x {}", f.combo, label)
            } else {
                label.to_string()
            };
            self.shout(
                &text,
                if risk > 0.5 { 319. } else { 278. },
                if text.len() > 13 { 27. } else { 33. },
                if active { f.age } else { 0.7 },
                hue,
            );
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(super) struct Mood {
    pub gaze: Vec2,
    pub cheeks: f32,
    pub cover: f32,
    pub squeeze: f32,
    pub fidget: f32,
    pub yawn: f32,
    pub excitement: f32,
    pub dip: f32,
    pub worry: f32,
}
impl Mood {
    pub fn new(
        g: &Game,
        x: f32,
        t: f32,
        active: bool,
        risk: f32,
        power: f32,
        dip: f32,
        play: f32,
    ) -> Self {
        if !active {
            return default();
        }
        let last = g.balls.iter().rev().find(|b| b.dropped);
        let gaze = last.map_or(Vec2::ZERO, |b| {
            vec2(
                ((b.p.x - x) / 37.).clamp(-4., 4.),
                ((b.p.y - 130.) / 64.).clamp(-4., 5.),
            )
        });
        let excitement = g
            .balls
            .iter()
            .filter(|b| b.dropped)
            .map(|b| attraction(g, b).length())
            .fold(power, f32::max);
        let yawn = if g.idle > 6. {
            let age = (g.idle - 6.).rem_euclid(9.);
            ease(age / 0.42) * ease((1.3 - age) / 0.45)
        } else {
            0.
        };
        let cover = if risk > 0.5 && last.is_some() {
            ease((g.release_age - 0.08) / 0.19) * (1. - 0.53 * ease((g.release_age - 0.34) / 0.28))
        } else {
            0.
        };
        let heavy = ((g.now as f32 - 5.) / 4.).clamp(0., 1.);
        Self {
            gaze,
            cheeks: heavy * (0.42 + 0.58 * dip) + risk * 0.24,
            cover,
            squeeze: heavy * (0.5 + 0.5 * (t * 8.).sin()),
            fidget: play,
            yawn,
            excitement,
            dip,
            worry: risk,
        }
    }
}
impl Canvas<'_> {
    pub(super) fn reactions(&mut self, g: &Game, x: f32, y: f32, active: bool) {
        if !active {
            return;
        }
        let m = self.mood;
        let t = self.clock.unwrap_or_default();
        if m.worry > 0.18 {
            for i in 0..3 {
                let u = (t * (1.2 + m.worry) + i as f32 * 0.34).fract();
                let h = 10. * m.worry * (u * std::f32::consts::PI).sin();
                let mut s = Sprite::from_image(self.art.puff.clone());
                s.color = color(AQUA, 0.92);
                self.put(s, x + 49. + 18. * u, y - 33. + u * 39., 0.6 * h, h, 0.32);
            }
        }
        if m.excitement > 0.1 {
            for side in [-1., 1.] {
                self.gleam(
                    vec2(x + side * 72., y - 32. + 4. * (8. * t).sin()),
                    m.excitement * 21.,
                    GOLD,
                    t,
                );
            }
        }
        if g.pinch.is_none()
            && g.fx
                .iter()
                .any(|f| f.age < 1.1 && (f.k >= 9 || f.combo >= 5))
        {
            self.text(
                if g.combo >= 5 { "WOW!" } else { "YAY!" },
                x,
                45. + 4. * (t * 10.).sin(),
                20.,
                GOLD,
            );
        }
    }
    // Shift the face panel with the falling fruit, preserving the silhouette.
    pub(super) fn look(&mut self, tex: Tex, at: Vec2, size: Vec2, angle: f32, look: Vec2) {
        if look.length_squared() < 0.01 {
            self.put(Sprite::from_image(tex), at.x, at.y, size.x, size.y, angle);
            return;
        }
        let orig = vec2(140., 108.);
        let xs = [0., 29., 111., 140.];
        let ys = [0., 30., 80., 108.];
        let dest = |i: usize, j: usize| {
            vec2(
                xs[i] + if i == 1 || i == 2 { look.x } else { 0. },
                ys[j] + if j == 1 || j == 2 { look.y } else { 0. },
            ) * size
                / orig
        };
        for i in 0..3 {
            for j in 0..3 {
                let mut s = Sprite::from_image(tex.clone());
                s.rect = Some(Rect::new(xs[i], ys[j], xs[i + 1], ys[j + 1]));
                let lo = dest(i, j);
                let hi = dest(i + 1, j + 1);
                let p = at + Vec2::from_angle(-angle).rotate((lo + hi - size) * 0.5);
                self.put(s, p.x, p.y, hi.x - lo.x + 0.12, hi.y - lo.y + 0.12, angle);
            }
        }
    }
}
