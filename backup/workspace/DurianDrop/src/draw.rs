use super::*;
#[path = "juice.rs"]
mod juice;
#[path = "menus.rs"]
mod menus;
#[path = "motion.rs"]
mod motion;
const WHITE: u32 = 0xffffff;
const HAND_SIZE: [f32; 11] = [41., 40., 43., 45., 58., 51., 57., 56., 65., 77., 86.];
const AQUA: u32 = 0x91faff;
const GOLD: u32 = 0xffdf82;
fn ease(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
// Staged poses 1–4 are preparation, 5–8 are the release and flight.
// Start the last four poses on actual contact, including an immediate merge.
#[derive(Clone, Copy)]
struct PinchPose {
    kind: usize,
    frame: usize,
    holding: bool,
    landing: Option<(f32, Vec2)>,
}
impl PinchPose {
    fn current(g: &Game, t: f32) -> Option<Self> {
        if g.page != Play {
            return None;
        }
        if let Some(drop) = g.pinch.filter(|_| g.motion) {
            let landing = drop
                .contact
                .map(|(at, p)| ((drop.age - at) * REACTION_RATE[drop.kind], p));
            let frame = if let Some((age, _)) = landing {
                let ends = LANDING_TIMES[drop.kind];
                12 - ends.len() + ends.partition_point(|&end| age >= end).min(ends.len() - 1)
            } else if drop.kind == 9 {
                1 + [0.13, 0.28, 0.475].partition_point(|&end| drop.age >= end)
            } else if drop.kind == 8 {
                1 + [0.13, 0.265, 0.49].partition_point(|&end| drop.age >= end)
            } else if drop.kind == 7 {
                1 + [0.145, 0.34, 0.59].partition_point(|&end| drop.age >= end)
            } else if drop.kind == 6 {
                1 + [0.125, 0.27, 0.48].partition_point(|&end| drop.age >= end)
            } else if drop.kind == 5 {
                1 + [0.135, 0.33, 0.59].partition_point(|&end| drop.age >= end)
            } else if drop.kind == 4 {
                2 + [0.64, 0.71, 0.78, 0.84, 1.05, 1.12, 1.21]
                    .partition_point(|&end| drop.age >= end)
            } else if drop.kind == 3 {
                // Keep the open, winking aim pose on the release side of input.
                2 + [0.095, 0.205, 0.295, 0.385, 0.48].partition_point(|&end| drop.age >= end)
            } else if drop.age < 0.066 {
                3
            } else if drop.age < 0.143 {
                4
            } else if drop.age < 0.255 {
                5
            } else if drop.age < 0.402 {
                6
            } else {
                7
            };
            return Some(Self {
                kind: drop.kind,
                frame,
                holding: false,
                landing,
            });
        }
        if g.now >= LANDING_TIMES.len() || g.wait > 0. {
            return None;
        }
        let cycle = t.rem_euclid(2.8);
        let frame = if !g.motion || g.now >= 5 {
            0
        } else if matches!(g.now, 3 | 4) {
            usize::from((0.82..2.15).contains(&cycle))
        } else if cycle < 0.7 {
            0
        } else if cycle < 1.1 {
            1
        } else if cycle < 2.36 {
            2
        } else if cycle < 2.55 {
            3
        } else {
            0
        };
        Some(Self {
            kind: g.now,
            frame,
            holding: true,
            landing: None,
        })
    }
    fn mango_cloud(self, c: &mut Canvas, x: f32, bob: f32) {
        let age = self.landing.map_or(0., |(t, _)| t);
        let pulse = |t: f32, w: f32| 1. - ease((age - t).abs() / w);
        let punch = pulse(0.285, 0.09) + pulse(0.52, 0.11) + pulse(0.69, 0.12) + pulse(0.87, 0.12);
        let dip = pulse(0.402, 0.11);
        let scale = 1. + 0.045 * punch - 0.035 * dip;
        let cx = x + if self.frame == 1 { -3. } else { 0. };
        let y = if self.holding { 144. } else { 130. } + bob - 9. * punch + 7. * dip;
        c.cel(
            self,
            cx,
            y + 8. * scale,
            216. * scale,
            160. * scale,
            0.045 * (punch - dip),
        );
        let Some((a, hit)) = self.landing else {
            return;
        };
        let u = ease(a / 0.36);
        let mut ring = Sprite::from_image(c.art.ring.clone());
        ring.color = color(GOLD, 1. - u);
        c.put(ring, hit.x, hit.y + 31., 82. + 61. * u, 22., 0.);
        for side in [-1., 1.] {
            for j in 0..3 {
                let f = j as f32;
                c.gleam(
                    hit + vec2(
                        side * (41. + u * (20. + f * 11.)),
                        16. - (u * std::f32::consts::PI).sin() * (22. + f * 17.),
                    ),
                    (1. - u) * (18. - f * 4.),
                    GOLD,
                    side * u,
                );
                if self.frame >= 9
                    && (side < 0. && (j != 1 || self.frame == 9) || side > 0. && j == 1)
                {
                    let twinkle = (a * 11. + side + f * 2.).sin();
                    c.gleam(
                        vec2(
                            cx + side * (67. + f * 10.),
                            y - 51. + 38. * f + 4. * twinkle,
                        ),
                        12. + 5. * twinkle + 6. * punch,
                        GOLD,
                        0.2 * side,
                    );
                }
            }
        }
        if self.frame >= 8 {
            let word = ["yes!", "BOOM!", "YEAH!", "YESSS!"][self.frame - 8];
            let tx = if cx <= 360. { cx + 67. } else { cx - 67. };
            c.text(
                word,
                tx.clamp(301., 419.),
                y - 66.,
                if self.frame == 8 {
                    13.
                } else {
                    16. + 2. * punch
                },
                if self.frame == 11 { GOLD } else { WHITE },
            );
        }
    }
    fn papaya_cloud(self, c: &mut Canvas, x: f32, bob: f32) {
        let age = self.landing.map_or(0., |(t, _)| t);
        let wipe = ease((age - 0.22) / 0.19) - ease((age - 0.55) / 0.17);
        let cheer = ease((age - 0.83) / 0.16) - ease((age - 0.99) / 0.19);
        let impact = if self.landing.is_some() {
            1. - ease(age / 0.13)
        } else {
            0.
        };
        let scale = 1. + 0.04 * impact + 0.035 * cheer;
        let cx = x + if self.holding { -7. } else { 4. * wipe };
        let y = if self.holding { 136. } else { 129. } + bob - 8. * impact + 5. * wipe - 9. * cheer;
        c.cel(
            self,
            cx,
            y + 7. * scale,
            216. * scale,
            162. * scale,
            0.055 * wipe,
        );
        let Some((a, hit)) = self.landing else {
            return;
        };
        let u = ease(a / 0.38);
        let mut ring = Sprite::from_image(c.art.ring.clone());
        ring.color = color(GOLD, 1. - u);
        c.put(ring, hit.x, hit.y + 43., 106. + 64. * u, 23., 0.);
        for side in [-1., 1.] {
            for j in 0..4 {
                let f = j as f32;
                c.gleam(
                    hit + vec2(
                        side * (49. + u * (19. + f * 9.)),
                        28. - (u * std::f32::consts::PI).sin() * (22. + f * 13.),
                    ),
                    (1. - u) * (20. - f * 4.),
                    if j == 1 { WHITE } else { GOLD },
                    side * u,
                );
                if self.frame == 11 && j < 3 && (side < 0. || j != 0) {
                    let shimmer = (a * 12. + side + f * 2.).sin();
                    c.gleam(
                        vec2(cx + side * (69. + f * 8.), y - 45. + 39. * f + 4. * shimmer),
                        12. + 5. * shimmer + 5. * cheer,
                        GOLD,
                        0.2 * side,
                    );
                }
            }
        }
        if self.frame == 8 {
            let t = ease((a - 0.365) / 0.15);
            c.glow(
                vec2(cx + 42. + 16. * t, y - 42. - 14. * t),
                18. * (1. - t),
                AQUA,
                0.9,
            );
        }
        if self.frame == 10 {
            let t = ease((a - 0.655) / 0.22);
            for j in 0..3 {
                let f = j as f32;
                c.glow(
                    vec2(cx + 40. + f * 7. + 20. * t, y + 33. + f * 6. + 13. * t),
                    (24. + 7. * f) * (1. - t),
                    0xd0f4ff,
                    0.95 * (1. - t),
                );
            }
        }
        let tx = if x <= 360. { x + 70. } else { x - 70. }.clamp(300., 418.);
        match self.frame {
            7 | 8 => c.text("phew!", tx, y - 52., 15., WHITE),
            9 => c.text("wipe!", tx, y - 61., 15., WHITE),
            10 => c.text("PHEW!", tx, y - 62., 16., WHITE),
            11 => {
                c.text("WE", tx, y - 64., 16., WHITE);
                c.text("DID IT!", tx, y - 47., 16., GOLD);
            }
            _ => {}
        }
    }
    fn jackfruit_cloud(self, c: &mut Canvas, x: f32, bob: f32) {
        let age = self.landing.map_or(0., |(t, _)| t);
        let shock = if self.landing.is_some() {
            1. - ease(age / 0.155)
        } else {
            0.
        };
        let pant = (age * 19.).sin() * (ease((age - 0.33) / 0.15) - ease((age - 0.8) / 0.13));
        let slump = ease((age - 0.16) / 0.24) + 0.7 * ease((age - 0.82) / 0.22);
        let y = if self.holding { 133. } else { 124. } + bob - 9. * shock + 10. * slump + 3. * pant;
        let scale = 1. + 0.07 * shock + 0.025 * pant;
        c.cel(self, x, y + 20. * scale, 184. * scale, 172. * scale, 0.);
        if self.frame <= 1 || matches!(self.frame, 8 | 9) {
            let side = if self.frame <= 1 { 1. } else { -1. };
            for j in 0..2 {
                let f = j as f32;
                let p = vec2(x + side * (53. + 6. * f), y - 30. + 11. * f + pant * 2.);
                c.glow(p, 17., AQUA, 0.8);
                c.put(
                    Sprite::from_color(color(0xaceaff, 0.96), Vec2::ONE),
                    p.x,
                    p.y,
                    7.,
                    2.6,
                    side * (0.5 - f * 0.7),
                );
            }
        }
        let Some((a, hit)) = self.landing else {
            return;
        };
        let u = ease(a / 0.35);
        let mut ring = Sprite::from_image(c.art.ring.clone());
        ring.color = color(GOLD, 1. - u);
        c.put(ring, hit.x, hit.y + 52., 125. + 54. * u, 20., 0.);
        for side in [-1., 1.] {
            for j in 0..4 {
                let f = j as f32;
                c.gleam(
                    hit + vec2(
                        side * (48. + u * (27. + f * 10.)),
                        35. - (u * std::f32::consts::PI).sin() * (25. + f * 14.),
                    ),
                    (1. - u) * (24. - f * 4.),
                    GOLD,
                    side * u,
                );
            }
        }
        let side = if x <= 360. { 1. } else { -1. };
        let tx = (x + side * 73.).clamp(303., 417.);
        let ty = y - 56.;
        match self.frame {
            6 => c.text("phew...", tx, ty, 14., WHITE),
            7 => c.text("so heavy!", tx, ty, 14., WHITE),
            8 => {
                c.text("huff", tx, ty - 8., 14., WHITE);
                c.text("puff...", tx, ty + 7., 14., WHITE);
            }
            9 => c.text("exhausted!", tx, ty, 13., WHITE),
            10 => {
                c.text("no energy", tx, ty - 9., 13., WHITE);
                c.text("left...", tx, ty + 6., 13., WHITE);
                c.text("whew...", x - side * 57., ty, 13., AQUA);
            }
            11 => {
                let t = ease((a - 1.12) / 0.31);
                c.text("Zzz...", tx, ty - 8. - 9. * t, 14., WHITE);
                c.text("tired victory!", tx, ty + 7., 12., GOLD);
                for j in 0..3 {
                    let f = j as f32;
                    c.gleam(
                        vec2(x - side * (33. + 12. * f), y - 48. + 7. * f - 6. * t),
                        14. - 3. * f,
                        GOLD,
                        t,
                    );
                }
            }
            _ => {}
        }
    }
    fn cloud(self, c: &mut Canvas, x: f32, bob: f32) {
        if self.kind == 9 {
            self.jackfruit_cloud(c, x, bob);
            return;
        }
        if self.kind == 8 {
            self.papaya_cloud(c, x, bob);
            return;
        }
        if self.kind == 7 {
            self.mango_cloud(c, x, bob);
            return;
        }
        if self.kind == 6 {
            let age = self.landing.map_or(0., |(a, _)| a);
            let impact = (1. - ease(age / 0.15)) * if self.landing.is_some() { 1. } else { 0. };
            let drift = ease((age - 0.22) / 0.43);
            let sleep = ease((age - 0.48) / 0.35);
            let breath = sleep * (age * 10.).sin();
            let y = if self.holding { 137. } else { 128. } + bob + 11. * drift - 8. * impact
                + 2.4 * breath;
            let cx = x - 6. * drift;
            let scale = 1. + 0.012 * breath + 0.035 * impact;
            if self.frame == 11 {
                c.glow(vec2(cx, y), 236., GOLD, 0.48);
            }
            c.cel(self, cx, y + 8. * scale, 232. * scale, 160. * scale, 0.);
            if let Some((a, p)) = self.landing {
                let u = ease(a / 0.37);
                let mut ring = Sprite::from_image(c.art.ring.clone());
                ring.color = color(GOLD, 1. - u);
                c.put(ring, p.x, p.y + 31., 75. + 54. * u, 18. + 8. * u, 0.);
                for side in [-1., 1.] {
                    for j in 0..3 {
                        let f = j as f32;
                        c.gleam(
                            p + vec2(
                                side * (39. + u * (18. + f * 9.)),
                                19. - (u * std::f32::consts::PI).sin() * (18. + f * 15.),
                            ),
                            (1. - u) * (16. - 3. * f),
                            if j == 0 { AQUA } else { WHITE },
                            side * u,
                        );
                        if self.frame >= 10 {
                            if side > 0. && j == 0 {
                                continue;
                            }
                            let phase = (a * 7. + f * 2. + side).sin();
                            c.gleam(
                                vec2(cx + side * (68. + 7. * f), y - 41. + f * 39. + phase * 4.),
                                (12. + phase * 5.) * sleep,
                                GOLD,
                                phase * 0.25,
                            );
                        }
                    }
                }
                let right = if cx < 365. { 1. } else { -1. };
                let tx = (cx + right * 67.).clamp(300., 418.);
                match self.frame {
                    9 => c.text("night night!", tx, y - 57., 12., WHITE),
                    10 => c.text("Zzz...", tx, y - 49. - (a - 0.7) * 35., 18., WHITE),
                    11 => {
                        c.text("NIGHT", tx, y - 67., 16., GOLD);
                        c.text("NIGHT!", tx, y - 50., 16., GOLD);
                    }
                    _ => {}
                }
            }
            return;
        }
        if self.kind == 5 {
            let age = self.landing.map_or(0., |(age, _)| age);
            let sweep = ease((age - 0.18) / 0.09) - ease((age - 0.27) / 0.1)
                + ease((age - 0.405) / 0.09)
                - ease((age - 0.495) / 0.12);
            let cheer = ease((age - 0.56) / 0.16) - ease((age - 0.76) / 0.22);
            let y = if self.holding { 136. } else { 129. } + bob + 4. * sweep - 9. * cheer;
            let wipe = if self.frame == 9 {
                (age - 0.44) / 0.125
            } else {
                0.
            };
            let scale = 1. + 0.035 * cheer + 0.045 * (wipe * std::f32::consts::PI).sin();
            c.cel(
                self,
                x + 4. * sweep - if self.frame == 10 { 5. } else { 0. },
                y + 6. * scale,
                208. * scale,
                164. * scale,
                if self.frame == 9 {
                    0.16 * ease(wipe) - 0.08
                } else {
                    0.
                },
            );
            if let Some((a, hit)) = self.landing {
                let u = ease(a / 0.45);
                let mut ring = Sprite::from_image(c.art.ring.clone());
                ring.color = color(if a < 0.14 { GOLD } else { AQUA }, 1. - u);
                c.put(ring, hit.x, hit.y + 27., 78. + 44. * u, 21., 0.);
                for side in [-1., 1.] {
                    c.gleam(
                        hit + vec2(side * (31. + u * 24.), -24. * u),
                        14. * (1. - u),
                        GOLD,
                        u,
                    );
                    c.gleam(
                        vec2(x + side * 69., y - 31.),
                        15. * cheer,
                        GOLD,
                        side * cheer,
                    );
                }
                for start in [0.29, 0.49] {
                    let t = (a - start) / 0.24;
                    if (0.0..1.).contains(&t) {
                        let center = vec2(x + 52. + 32. * t, y + 13. - 37. * t);
                        for (i, d) in [vec2(0., 0.), vec2(-9., 3.), vec2(7., -5.), vec2(7., 6.)]
                            .into_iter()
                            .enumerate()
                        {
                            c.glow(
                                center + d * (0.65 + t),
                                if i == 0 { 34. } else { 22. },
                                0xffe4fc,
                                0.95 * (1. - t),
                            );
                        }
                        c.gleam(center + vec2(9., -12.), 12. * (1. - t), GOLD, t);
                    }
                }
            }
            return;
        }
        if self.kind == 4 {
            let age = self.landing.map_or(0., |(age, _)| age);
            let cheer = ease((age - 0.105) / 0.12) - ease((age - 0.25) / 0.32);
            let y = [
                136., 130., 138., 135., 134., 133., 130., 128., 128., 128., 130., 129.,
            ][self.frame]
                + bob
                - 12. * cheer;
            let scale = 1. + 0.055 * cheer;
            c.cel(self, x, y + 8. * scale, 208. * scale, 164. * scale, 0.);
            if let Some((age, p)) = self.landing {
                let u = ease(age / 0.61);
                let mut ring = Sprite::from_image(c.art.ring.clone());
                ring.color = color(if age < 0.12 { GOLD } else { AQUA }, 1. - u);
                c.put(ring, p.x, p.y + 24., 72. + 32. * u, 15. + 7. * u, 0.);
                for side in [-1., 1.] {
                    for i in 0..4 {
                        let j = i as f32;
                        let at = p + vec2(
                            side * (24. + j * 5. + 25. * u),
                            15. - (u * std::f32::consts::PI).sin() * (18. + j * 13.),
                        );
                        c.gleam(
                            at,
                            (1. - u) * (16. - j * 2.),
                            if i % 2 == 0 { AQUA } else { GOLD },
                            side * u,
                        );
                    }
                    c.gleam(vec2(x + side * 78., y - 44.), cheer * 16., GOLD, side * u);
                }
            }
            return;
        }
        let (rise, scale) = if let Some((age, _)) = self.landing
            && self.kind == 3
        {
            let peek = ease((age - 0.09) / 0.16) - ease((age - 0.39) / 0.18);
            let lift = ease((age - 0.39) / 0.15) - ease((age - 0.54) / 0.25);
            (9. * lift - 6. * peek, 1. + 0.065 * peek + 0.03 * lift)
        } else if let Some((age, _)) = self.landing
            && self.kind == 2
        {
            let crouch = ease((age - 0.08) / 0.12) - ease((age - 0.20) / 0.08);
            let punch = ease((age - 0.20) / 0.09) - ease((age - 0.29) / 0.16);
            (13. * punch - 8. * crouch, 1. + 0.07 * punch - 0.04 * crouch)
        } else if let Some((age, _)) = self.landing
            && self.kind == 1
        {
            let breath = ease((age - 0.07) / 0.18) - ease((age - 0.25) / 0.19);
            (6. * (age * 4.13).sin() - 9. * breath, 1. - 0.045 * breath)
        } else if let Some((age, _)) = self.landing {
            let clap = 1. - ease((age - 0.20).abs() / 0.085);
            let cheer = ((age - 0.26) / 0.23).clamp(0., 1.);
            (
                -6. * clap + 12. * (cheer * std::f32::consts::PI).sin(),
                1. + 0.045 * clap,
            )
        } else {
            (0., 1.)
        };
        let dx = if self.kind == 3 {
            [3., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.]
        } else if self.kind != 0 {
            [2., 0., -8., -2., 5., 6., -4., -1., 5., 0., -3., 0.]
        } else {
            [4., 0., -7., -1., 6., 6., -4., -1., 6., 0., -3., 1.]
        }[self.frame];
        let cx = x - dx * 0.45;
        let y = if self.holding && self.kind == 3 {
            141.
        } else {
            125.
        } + bob
            - rise;
        c.cel(self, cx, y + 11. * scale, 208. * scale, 150. * scale, 0.);
        if self.kind == 1 {
            if let Some((age, _)) = self.landing {
                let u = ease((age - 0.25) / 0.26);
                let fade = 1. - ease((age - 0.60) / 0.16);
                if self.frame == 9 {
                    for (j, (px, py)) in [(63., -25.), (80., -29.), (74., -9.)]
                        .into_iter()
                        .enumerate()
                    {
                        let s =
                            (10. + j as f32 * 3.) * ease((age - 0.07 - j as f32 * 0.025) / 0.09);
                        c.img(&c.art.heart, cx + px, y + py, s, s);
                    }
                } else if self.frame >= 10 {
                    let p = vec2(cx + 34. + 52. * u, y + 13. - 48. * u);
                    let s = (12. + 17. * (u * std::f32::consts::PI).sin() + 5. * u) * fade;
                    c.img(&c.art.heart, p.x, p.y, s, s);
                    c.gleam(p + vec2(-13., -11.), 11. * fade, GOLD, u);
                    c.gleam(p + vec2(11., 12.), 9. * fade, WHITE, u);
                }
            }
        } else if self.kind == 2 {
            if let Some((age, _)) = self.landing
                && self.frame >= 10
            {
                let side = if self.frame == 10 { 1. } else { -1. };
                let u = if self.frame == 10 {
                    (age - 0.225) / 0.19
                } else {
                    (age - 0.415) / 0.305
                };
                let fist = vec2(cx + side * 74. * scale, y - 14.);
                for (i, d) in [vec2(-17., -22.), vec2(8., -28.), vec2(23., 5.)]
                    .iter()
                    .enumerate()
                {
                    let ray = vec2(d.x * side, d.y);
                    let size = (1. - u) * (if i == 0 { 19. } else { 14. });
                    c.gleam(fist + ray * (1. + u * 0.6), size, GOLD, side * u);
                }
            }
        } else if self.kind == 3 {
            if let Some((age, _)) = self.landing
                && self.frame == 11
            {
                let u = (age - 0.47) / 0.32;
                for side in [-1., 1.] {
                    for j in 0..3 {
                        let f = j as f32;
                        let size = (16. - 3. * f) * (1. - u);
                        c.gleam(
                            vec2(
                                cx + side * (54. + 9. * f + u * 9.),
                                y - 39. + 13. * f - u * 11.,
                            ),
                            size,
                            if side < 0. { AQUA } else { GOLD },
                            side * u,
                        );
                    }
                }
            }
        } else if self.frame == 10 {
            for side in [-1., 1.] {
                c.gleam(vec2(cx + side * 32., y + 18.), 14., GOLD, 0.3);
            }
        }
        if let Some((age, p)) = self.landing {
            let u = (age / 0.48).min(1.);
            let w = 42. + 42. * u;
            let mut ring = Sprite::from_image(c.art.ring.clone());
            ring.color = color(if u < 0.4 { GOLD } else { AQUA }, 1. - u);
            c.put(ring, p.x, p.y + 8., w, w * 0.23, 0.);
            for side in [-1., 1.] {
                for j in 0..3 {
                    let f = j as f32;
                    let at = p + vec2(
                        side * (14. + u * (12. + f * 8.)),
                        4. - (u * 3.14).sin() * (35. - 9. * f),
                    );
                    c.gleam(
                        at,
                        (1. - u) * (13. + f * 2.),
                        if j == 1 { AQUA } else { GOLD },
                        side * u * 2.,
                    );
                }
            }
        }
    }
    fn trail(self, c: &mut Canvas, p: Vec2, age: f32) {
        if self.landing.is_some()
            || (self.kind == 4 && (age < 0.65 || (135.0..190.).contains(&p.y)))
        {
            return;
        }
        let r = R[self.kind];
        let heavy = self.kind == 9;
        let hue = if heavy || self.kind <= 4 { GOLD } else { WHITE };
        let height = (14. + r * 0.3) * ease((age - 0.045) / 0.1);
        for side in [-1., 1.] {
            let x = p.x + side * (r + 6.);
            let y = p.y - r * 0.48;
            c.boxy(x, y, 1.5, height, hue, 0.73);
            if heavy && age > 0.1 && age < 0.32 {
                for j in 0..6 {
                    c.boxy(
                        x,
                        y + height * 0.5 + j as f32,
                        (6 - j) as f32 * 1.6,
                        1.3,
                        GOLD,
                        1.,
                    );
                }
            } else if self.kind <= 2 && (6..=7).contains(&self.frame) {
                c.gleam(vec2(x, p.y), 11., GOLD, age * 5.);
            } else if self.kind >= 4 && !heavy {
                c.boxy(x + side * 6., y - 5., 1.2, height * 0.66, hue, 0.56);
            }
        }
    }
}
struct Grip {
    center: f32,
    open: f32,
    ready: f32,
    kind: usize,
    from: usize,
    to: usize,
    age: f32,
}
impl Grip {
    fn pose(g: &Game) -> Self {
        let (x, last) = g.released;
        let duration = DURATION[last];
        let age = duration - g.wait;
        // The star stays in flight until it returns through the release point.
        let toss = last == 4;
        let shift = if toss {
            ease((age - 0.90) / 0.32)
        } else {
            ease((age - 0.10) / (duration - 0.15))
        };
        let open = if toss {
            // Quick lift, a little overshoot, then float down behind the star.
            let lift = 1. - (1. - (age / 0.245).clamp(0., 1.)).powi(2);
            let settle = 1. + 0.066 * (ease(age / 0.235) - ease((age - 0.235) / 0.21));
            lift * settle * (1. - ease((age - 0.56) / 0.56))
        } else {
            ease(age / 0.115) * (1. - ease((age - duration * 0.46) / (duration * 0.54)))
        };
        let ready = if toss {
            ease((age - 1.04) / 0.24)
        } else {
            ease((age / duration - 0.45) / 0.55)
        };
        Self {
            center: x + (g.x - x) * shift,
            open: if g.motion { open } else { 0. },
            ready,
            kind: if ready > 0.5 { g.now } else { last },
            from: last,
            to: g.now,
            age,
        }
    }
    fn size(k: usize) -> f32 {
        [34., 42., 46., 52., 58., 59., 66., 66., 72., 80., 86.][k]
    }
    fn palm(&self, side: f32, bob: f32) -> Vec2 {
        let (p, q, _, _) = Self::hand(side, self.from, self.open);
        let next = if self.from == 10 && self.to < 3 {
            if side < 0. {
                vec2(-17., 166.)
            } else {
                vec2(72., 184.)
            }
        } else {
            Self::hand(side, self.to, 0.).0
        };
        let mut reach = p.lerp(q, self.open);
        if self.from == 4 {
            // Sweep around the cheeks instead of passing through the shoulder.
            let u = self.open.clamp(0., 1.);
            reach.x += side * 28. * (std::f32::consts::PI * u).sin();
        }
        vec2(self.center, bob) + reach.lerp(next, self.ready)
    }
    fn star_weight(&self) -> f32 {
        (if self.from == 4 { 1. - self.ready } else { 0. })
            + (if self.to == 4 { self.ready } else { 0. })
    }
    fn star_spread(&self) -> f32 {
        if self.from != 4 {
            return 0.;
        }
        ease((self.open - 0.04) / 0.86) * (1. - self.ready)
    }
    fn wrist(&self, side: f32, bob: f32, shoulder: Vec2) -> Vec2 {
        let palm = self.palm(side, bob);
        let d = palm - shoulder;
        // On short reaches, angle the cuff toward the crook of the elbow.
        let back = -d + d.perp().normalize_or_zero() * (-side * 16.);
        let normal = back.normalize_or_zero() * d.length().min(10.);
        let angle = self.fingers(side).1;
        // Curl under the fruit, then bring the cuff below the open palm.
        // Interpolating angles avoids a backwards snap at opposing tangents.
        let u = self.open.clamp(0., 1.);
        let roll = ease(u / 0.49);
        let cuff_angle = angle.abs() * (1. - roll) + (2.53 - 0.71 * ease((u - 0.49) / 0.51)) * roll;
        // As the palm turns edge-on, tuck the cuff into its narrower silhouette.
        let profile = (self.star_spread() * std::f32::consts::PI).sin();
        let cuff =
            vec2(side * cuff_angle.cos(), cuff_angle.sin()) * (10. - 3.4 * profile * profile);
        palm + normal.lerp(cuff, self.star_weight())
    }
    fn fingers(&self, side: f32) -> (usize, f32) {
        let (_, _, a, angle) = Self::hand(side, self.from, self.open);
        let (_, _, b, target) = Self::hand(side, self.to, 0.);
        (
            if self.ready < 0.5 { a } else { b },
            angle + (target - angle) * self.ready,
        )
    }
    fn hand(s: f32, kind: usize, o: f32) -> (Vec2, Vec2, usize, f32) {
        let left = s < 0.;
        let rest = (vec2(86., 178.), vec2(94., 181.), 4, 1.85 + 0.28 * o);
        match kind {
            0 if left => (vec2(-13., 180.), vec2(-40., 174.), 2, -0.43 + o * 0.68),
            0 => (vec2(27., 175.), vec2(55., 174.), 0, 0.64 + o),
            1 if left => (vec2(-11., 177.), vec2(-27., 164.), 2, -0.58 - o * 0.52),
            1 => rest,
            2 if left => (vec2(-21., 185.), vec2(-40., 165.), 4, -0.48 - o * 1.54),
            2 => rest,
            3 => (
                vec2(20. * s, 178.),
                vec2(36. * s, 201.),
                2,
                s * (0.75 + o * 0.62),
            ),
            4 => (
                vec2(29. * s, 205.),
                vec2(68. * s, 108.),
                0,
                -s * (0.18 + 1.66 * ease((o - 0.06) / 0.85) + 0.07 * o),
            ),
            5 if left => (vec2(-30., 211.), vec2(-56., 176.), 4, -0.38 - 1.4 * o),
            5 => (vec2(19., 175.), vec2(48., 181.), 4, 0.38 + 1.57 * o),
            6 => (
                vec2(24. * s, 176.),
                vec2(37. * s, 197.),
                1,
                -s * (1.28 + 0.27 * o),
            ),
            7 if left => (vec2(-26., 177.), vec2(-50., 164.), 4, -0.46 - o * 1.97),
            7 => rest,
            8 => (
                vec2(33. * s, 188.),
                vec2(49. * s, 206.),
                0,
                s * (0.43 + 0.85 * o),
            ),
            9 => (
                vec2(34. * s, 185.),
                vec2(57. * s, 202.),
                0,
                s * (0.23 + 1.06 * o),
            ),
            // The heavy mitts swing out and trail the wrist as the durian clears.
            _ => (
                vec2(42. * s, 185.),
                vec2(
                    (62. + 10. * (o * std::f32::consts::PI).sin()) * s,
                    195. + 9. * o,
                ),
                3,
                s * (0.38 + 0.85 * ease(o)),
            ),
        }
    }
}
fn color(c: u32, a: f32) -> Color {
    Color::srgba_u8((c >> 16) as u8, (c >> 8) as u8, c as u8, (a * 255.) as u8)
}
struct Canvas<'a> {
    mood: juice::Mood,
    art: &'a Art,
    motion: &'a mut motion::Track,
    clock: Option<f32>,
    items: Vec<(Sprite, Transform)>,
}
#[derive(Clone, Copy)]
enum Actor {
    Hud(u32),
    Rank(u32),
    Ball(u32),
}
impl Actor {
    fn blinking(self, t: f32) -> bool {
        match self {
            Self::Hud(i) => blink::group(t, i, 13),
            Self::Rank(i) => blink::group(t, i, 7),
            Self::Ball(i) => blink::ball(t, i),
        }
    }
    fn phase(self) -> f32 {
        match self {
            Self::Hud(i) | Self::Rank(i) | Self::Ball(i) => i as f32 * 1.379,
        }
    }
}
impl Canvas<'_> {
    fn put(&mut self, mut s: Sprite, x: f32, y: f32, w: f32, h: f32, rot: f32) {
        s.custom_size = Some(vec2(w, h));
        self.items.push((
            s,
            Transform::from_xyz(x - 360., 360. - y, self.items.len() as f32 * 0.1)
                .with_rotation(Quat::from_rotation_z(rot)),
        ))
    }
    fn img(&mut self, h: &Tex, x: f32, y: f32, w: f32, b: f32) {
        self.put(Sprite::from_image(h.clone()), x, y, w, b, 0.)
    }
    fn boxy(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        self.put(Sprite::from_color(color(c, a), Vec2::ONE), x, y, w, h, 0.)
    }
    fn text(&mut self, s: &str, x: f32, y: f32, size: f32, c: u32) {
        let scale = size / 38.;
        let glyph = |b: u8| &self.art.glyphs[(b - 32) as usize];
        let mut at = x - s.bytes().map(|b| glyph(b).1).sum::<f32>() * scale * 0.5;
        for b in s.bytes() {
            let (h, w) = glyph(b);
            self.put(
                Sprite {
                    color: color(c, 1.),
                    ..Sprite::from_image(h.clone())
                },
                at + 27. * scale,
                y,
                64. * scale,
                64. * scale,
                0.,
            );
            at += w * scale
        }
    }
    fn sparkle(&mut self, x: f32, y: f32, w: f32, c: u32, angle: f32) {
        self.put(
            Sprite {
                color: color(c, 1.),
                ..Sprite::from_image(self.art.star.clone())
            },
            x,
            y,
            w,
            w,
            angle,
        )
    }
    fn glow(&mut self, pos: Vec2, size: f32, hue: u32, strength: f32) {
        let mut spr = Sprite::from_image(self.art.halo.clone());
        spr.color = color(hue, strength);
        self.put(spr, pos.x, pos.y, size, size, 0.);
    }
    fn gleam(&mut self, pos: Vec2, size: f32, hue: u32, angle: f32) {
        self.glow(pos, size * 2.5, hue, 0.48);
        self.sparkle(pos.x, pos.y, size, hue, angle);
        self.sparkle(pos.x, pos.y, size * 0.57, WHITE, angle + 0.78);
    }
    fn wordmark(&mut self, main: bool, bounce: f32) {
        let t = self.clock.unwrap_or(0.);
        let wave = (t * 2.55).sin();
        let tilt = (t * 1.84).sin();
        let beat = if self.clock.is_some() {
            (1. - ((t % 4.8) - 1.15).abs() / 0.46).max(0.).powi(2)
        } else {
            0.
        };
        let base = if main { 1. } else { 0.626 };
        let center = if main {
            vec2(364. + 2. * tilt, 182. + 5.5 * wave - 5. * beat)
        } else {
            vec2(143., 99. + 3.5 * wave - 4. * bounce)
        };
        let scale = base
            * vec2(
                1. + 0.021 * wave + 0.055 * bounce - 0.018 * beat,
                1. - 0.013 * wave + 0.085 * bounce + 0.06 * beat,
            );
        let rot = if main {
            0.029 * tilt
        } else {
            0.042 * tilt + 0.045 * bounce
        };
        let place = |x: f32, y: f32| {
            center + Vec2::from_angle(-rot).rotate(vec2(x - 216., y - 108.) * scale)
        };
        self.glow(center, 410. * base, 0x903afa, 0.34);
        let mut layers = vec![];
        for (i, part) in self.art.logo.iter().enumerate() {
            let n = i as f32;
            let phase = t * (if i < 10 { 3.3 } else { 2.7 + 0.14 * n }) - n * 0.69;
            let pulse = (1. - ((t - n * 0.062).rem_euclid(4.8) - 1.05).abs() / 0.27).max(0.);
            let lift = if self.clock.is_some() {
                phase.sin() * (if i < 10 { 2.4 } else { 4. })
                    + pulse * (6. + bounce * 3.)
                    + bounce * (n * 1.5).cos() * 6.
            } else {
                0.
            };
            let pos = place(part.at.x, part.at.y - lift);
            let spin = rot + lift * (if i < 10 { 0.009 } else { 0.018 });
            let sz = part.size * scale * vec2(1. - lift * 0.003, 1. + lift * 0.006);
            layers.push((pos, spin, sz));
            self.put(
                Sprite::from_image(part.border.clone()),
                pos.x,
                pos.y,
                sz.x,
                sz.y,
                spin,
            );
        }
        for (i, (pos, angle, sz)) in layers.into_iter().enumerate() {
            let part = &self.art.logo[i];
            self.put(
                Sprite::from_image(part.face.clone()),
                pos.x,
                pos.y,
                sz.x,
                sz.y,
                angle,
            );
            if self.clock.is_some() {
                let sweep = ((t + 0.54) % if main { 4.8 } else { 6.2 }) * 320. - 80. - part.at.x;
                for lane in -2..=2 {
                    let x = part.size.x * 0.5 + sweep + lane as f32 * 6.;
                    if x < 0. || x + 6. > part.size.x {
                        continue;
                    }
                    let mut glint = Sprite::from_image(part.gloss.clone());
                    glint.rect = Some(Rect::new(
                        x * LOGO_SCALE,
                        0.,
                        (x + 6.) * LOGO_SCALE,
                        part.size.y * LOGO_SCALE,
                    ));
                    glint.color = color(WHITE, 0.43 - 0.16 * (lane as f32).abs());
                    let w = sz.x / part.size.x;
                    let at = pos + Vec2::from_angle(-angle) * ((x + 3. - part.size.x * 0.5) * w);
                    self.put(glint, at.x, at.y, 6. * w, sz.y, angle);
                }
            }
        }
        for (i, (x, y, s)) in [
            (24., 104., 30.),
            (93., 30., 32.),
            (385., 48., 42.),
            (401., 81., 26.),
            (306., 198., 30.),
            (74., 138., 18.),
        ]
        .into_iter()
        .enumerate()
        {
            let phase = t * (2. + i as f32 * 0.19) + i as f32 * 2.4;
            let lift = if self.clock.is_some() {
                phase.sin()
            } else {
                0.
            };
            self.gleam(
                place(x, y + lift * 3.),
                base * s * (1. + 0.16 * lift),
                GOLD,
                lift * 0.32,
            );
        }
        if self.clock.is_none() {
            return;
        }
        for (n, (x, y)) in [
            (65., 69.),
            (130., 151.),
            (208., 46.),
            (278., 144.),
            (321., 52.),
            (390., 102.),
        ]
        .into_iter()
        .enumerate()
        {
            let v = (t * 3.1 + n as f32 * 2.36).sin().max(0.).powi(6);
            if v > 0.03 {
                self.gleam(place(x, y), base * (7. + 21. * v), WHITE, tilt * 0.48);
            }
        }
    }
    fn prompt(&mut self, t: f32) {
        let msg = "PRESS ANY BUTTON TO START";
        let scale = 18. / 38.;
        let width = |b: u8| self.art.glyphs[(b - 32) as usize].1 * scale;
        let half = msg.bytes().map(width).sum::<f32>() / 2.;
        let mut x = 360. - half;
        for b in msg.bytes() {
            let w = width(b);
            let phase = (t % 3.8) * 162. - 100.;
            let lit = if self.clock.is_some() {
                (1. - (x - 220. - phase).abs() / 49.).max(0.).powi(2)
            } else {
                0.
            };
            let y = 517. - lit * 2.5;
            let mut glyph = Sprite::from_image(self.art.glyphs[(b - 32) as usize].0.clone());
            if lit > 0.01 {
                self.glow(vec2(x + w * 0.5, y), 31., 0x59eaff, lit * 0.75);
            }
            glyph.color = Color::srgb(1. - lit * 0.38, 0.91 + lit * 0.09, 1.);
            self.put(
                glyph,
                x + 27. * scale,
                y,
                64. * scale,
                64. * scale * (1. + lit * 0.1),
                0.,
            );
            x += w;
        }
        for side in [-1., 1.] {
            let p = vec2(360. + side * (half + 17.), 517.);
            self.glow(p, 42., GOLD, 0.66);
            self.put(
                Sprite::from_image(self.art.star.clone()),
                p.x,
                p.y,
                18.,
                18.,
                side * t * 0.8,
            );
            self.sparkle(p.x, p.y, 20. + 4. * (t * 3.).sin(), GOLD, 0.);
        }
    }
    fn fruit(
        &mut self,
        k: usize,
        x: f32,
        y: f32,
        size: f32,
        spin: f32,
        squash: f32,
        actor: Actor,
        happy: bool,
        falling: bool,
    ) {
        let frame = if falling {
            3
        } else if self.clock.is_some_and(|t| actor.blinking(t)) {
            1
        } else if happy
            || self
                .clock
                .is_some_and(|t| (t + actor.phase()).rem_euclid(5.) > 4.2)
        {
            2
        } else {
            0
        };
        let dims = self.art.dims[k];

        let is_ball = matches!(actor, Actor::Ball(_));
        let scale = if is_ball {
            shape::art_scale(k) * size / (R[k] * 2.)
        } else {
            size / (dims.x * dims.y).sqrt()
        };
        let stretch = vec2(1. + squash, 1. - squash);
        let at = if is_ball {
            vec2(x, y)
                + Vec2::from_angle(-spin)
                    .rotate((dims * 0.5 - shape::art_offset(k)) * scale * stretch)
        } else {
            vec2(x, y)
        };
        self.put(
            Sprite::from_image(
                if !is_ball && size <= 32. {
                    &self.art.icons
                } else {
                    &self.art.fruit
                }[k][frame]
                    .clone(),
            ),
            at.x,
            at.y,
            dims.x * scale * stretch.x,
            dims.y * scale * stretch.y,
            spin,
        )
    }
}
fn score(n: u32) -> String {
    if n < 1000 {
        n.to_string()
    } else {
        format!("{},{:03}", n / 1000, n % 1000)
    }
}
#[derive(Component)]
pub struct Layer;
pub fn paint(
    mut cmd: Commands,
    a: Res<Art>,
    mut track: Local<motion::Track>,
    mut focus: Local<menus::Focus>,
    mut last_pose: Local<Vec<(Sprite, Transform)>>,
    g: Res<Game>,
    time: Res<Time>,
    mut pool: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<Layer>>,
) {
    let t = if g.motion { time.elapsed_secs() } else { 0. };
    if !g.motion
        || g.page != Play
        || (PinchPose::current(&g, t).is_none() && track.catch(t).0 >= 1.)
    {
        *track = default();
    }
    let mut c = Canvas {
        mood: default(),
        motion: &mut track,
        art: &a,
        clock: g.motion.then_some(t),
        items: vec![],
    };
    let id = match g.page {
        Title | Options => 0,
        Play | Pause => 1,
        End => 2,
        Board => 3,
        Mode => 4,
        Help => 6,
        Roster => 8,
    };
    focus.update(&g, t);
    let active = g.motion && g.page == Play;
    let power = if active { juice::power(&g) } else { 0. };
    let risk = juice::pressure(&g);
    if id == 1 {
        c.glass(
            if g.mode == 2 { 7 } else { 1 },
            if active { juice::weight(&g) * 8. } else { 0. },
        );
    } else {
        c.img(&a.bg[id], 360., 360., 720., 720.);
    }
    c.foliage(if id == 1 && g.mode == 2 { 7 } else { id }, t, power);
    if id == 0 {
        for (i, (poses, pos, dims)) in a.cast.iter().enumerate() {
            let shut = g.motion && blink::group(t, i as u32, 13);
            let phase = t * 2.6 + i as f32 * 1.4;
            let lift = if g.motion && g.page == Title {
                phase.sin()
            } else {
                0.
            };
            let bounce = if i == 2 { 4. } else { 2.7 };
            c.put(
                Sprite::from_image(poses[shut as usize].clone()),
                pos.x,
                pos.y - lift * bounce,
                dims.x * (1. - lift * 0.012),
                dims.y * (1. + lift * 0.016),
                lift * 0.035,
            );
        }
    }
    let pulse = (t * 4.).sin();

    let release = if active {
        g.wait.max(0.) / DURATION[g.released.1]
    } else {
        0.
    };
    let joy = if active { g.chain.max(0.) / 0.78 } else { 0. };
    let kick = (release * std::f32::consts::TAU * -1.).sin() * release;
    let hop = ((1. - joy) * std::f32::consts::TAU).sin() * joy;
    if id == 0 {
        c.wordmark(true, 0.);
        let blink = g.motion && blink::group(t, 11, 13);
        let flight = if g.motion { (t * 2.55).sin() } else { 0. };
        let center = vec2(470. + flight * 7., 66. - flight * 4.);
        let flap = 0.42 * (t * 11.).sin() + 0.08 * (t * 22.).sin();
        for side in [-1., 1.] {
            let mut wing = Sprite::from_image(a.wing.clone());
            wing.flip_x = side > 0.;
            let tip = Vec2::from_angle(flap).rotate(vec2(9., 6.));
            let at = center + vec2(side * (31. + tip.x), 2. - tip.y - side * flight * 2.);
            c.put(wing, at.x, at.y, 24., 29., side * flap + flight * 0.064);
        }
        c.put(
            Sprite::from_image(a.mascot[blink as usize].clone()),
            470. + flight * 7.,
            66. - flight * 4.,
            105.,
            77.,
            flight * 0.064,
        );
        c.prompt(t);
        c.text(
            concat!("v", env!("CARGO_PKG_VERSION")),
            34.,
            705.,
            11.,
            0xc4afd9,
        );
    }
    c.illustrations(&g, &focus);
    match g.page {
        Mode => {
            c.img(&a.frame, 553., 644., 154., 35.);
            c.text("DROP PRACTICE", 553., 644., 15., AQUA);
        }
        Roster => {
            c.boxy(360., 360., 720., 720., 0x171436, 1.);
            c.img(&a.bg[8], 360., 321., 720., 540.);
            c.text("LYCHEE", 275., 245., 17., 0xffbddf);
            c.text("BACK TO HOW TO PLAY", 360., 650., 16., WHITE);
        }
        Help => {
            c.text("Lychee", 198., 497., 13., WHITE);
            c.img(&a.frame, 569., 653., 166., 33.);
            c.text("FRUIT ROSTER", 569., 653., 16., WHITE);
            if g.sel == 1 {
                c.sparkle(490., 653., 18., GOLD, 0.)
            }
        }
        Title => {}
        Play | Pause => {
            let hud = if g.mode == 2 { 76. } else { 95. };
            c.wordmark(false, hop + 0.26 * kick + power * 0.58);
            for (k, (x, y)) in WHEEL.into_iter().enumerate() {
                c.fruit(
                    k,
                    x as f32,
                    y as f32,
                    if k < 2 { 19. } else { 27. },
                    0.,
                    0.,
                    Actor::Hud(k as u32),
                    false,
                    false,
                )
            }
            let pinch = PinchPose::current(&g, t);
            let preview = if active {
                let u = (g.release_age / 0.42).min(1.);
                (u * std::f32::consts::PI).sin()
            } else {
                0.
            };
            c.fruit(
                if pinch.is_some_and(|pose| !pose.holding) {
                    g.now
                } else {
                    g.next
                },
                505.,
                86. - preview * 9.,
                47. + 5. * preview,
                pulse * 0.07,
                0.,
                Actor::Hud(10),
                false,
                false,
            );
            let (display, collect) = if active {
                juice::roll(&g)
            } else {
                (g.score, 0.)
            };
            c.text(
                &score(display),
                hud,
                249. - 4. * collect,
                (if g.score > 9999 { 25. } else { 31. }) * (1. + 0.13 * hop + 0.15 * collect),
                AQUA,
            );
            c.text(&score(g.best(2).0.max(g.score)), hud, 297., 20., WHITE);
            if g.mode == 1 {
                c.text(
                    &format!("{} s", (60. - g.time).ceil() as i32),
                    95.,
                    503.,
                    28.,
                    GOLD,
                )
            }
            let grip = Grip::pose(&g);
            let (catch, origin, old_hands) = if pinch.is_none() {
                c.motion.catch(t)
            } else {
                (1., Vec2::ZERO, [Vec2::ZERO; 2])
            };
            let last_center = vec2(grip.center, 0.) + origin;
            let hand_shift = |side: f32| {
                let j = usize::from(side > 0.);
                let start = last_center + old_hands[j] + vec2(0., 14.);
                let finish = grip.palm(side, 0.);
                (start - finish) * (1. - catch)
                    + vec2(side * 12., -5.) * (std::f32::consts::PI * catch).sin()
            };
            let k = grip.kind;
            {
                let label = if let Some(pose) = pinch {
                    pose.kind
                } else if g.wait > 0.12 {
                    g.released.1
                } else {
                    g.now
                };
                c.text("CLOUD DROP", hud, 355., 14., AQUA);
                c.fruit(
                    label,
                    hud,
                    393.,
                    54.,
                    pulse * 0.06,
                    0.,
                    Actor::Rank(4),
                    false,
                    false,
                );
                c.text(&NAMES[label].to_uppercase(), hud, 430., 14., WHITE);
                c.img(&a.frame, hud, 455., 117., 24.);
                c.text(TECHNIQUE[label], hud, 455., 11., AQUA);
                if g.mode == PRACTICE {
                    c.boxy(hud, 258., 115., 102., 0x382555, 1.);
                    c.text("PRACTICE", hud, 222., 18., GOLD);
                    c.text("UP / DOWN", hud, 250., 15., AQUA);
                    c.text("Pick a fruit", hud, 271., 14., WHITE);
                    c.text("or tap the wheel", hud, 291., 12., WHITE);
                }
            }
            let toss = active && g.released.1 == 4 && g.wait > 0.;
            let offsets = [-14., 23., 39., 0., 0., -24., 0., 34., -6., 0., 0.];
            let lean = offsets[grip.from] * (1. - grip.ready) + offsets[grip.to] * grip.ready;
            let cloud_x = if g.page == Pause {
                360.
            } else {
                (grip.center + lean).clamp(222., 492.)
            };
            let dip = if active {
                (1. - g.windup / 0.083).clamp(0., 1.)
            } else {
                0.
            };
            let dip = if active && g.windup > 0. {
                ease(dip)
            } else if active {
                1. - ease(g.release_age / 0.16)
            } else {
                0.
            };
            let play = if active && g.idle > 4. {
                ease((g.idle - 4.) / 0.7) * (t * 4.).sin()
            } else {
                0.
            };
            let bob = if active {
                (t * 3.).sin() * 3. + dip * 8. - power * 10. + play * 2.
            } else {
                0.
            };
            c.mood = juice::Mood::new(&g, grip.center, t, active, risk, power, dip, play);
            let strain = if pinch.is_none() && active && k >= 8 {
                (t * 5.).sin() * (k - 7) as f32 * 0.45 * (1. - grip.open)
            } else {
                0.
            };
            // Let the winged cloud settle into the next illustrated hold
            // before the cooldown ends. Both poses use the same eye line.
            let handoff = if active && grip.from == 10 && grip.to < 10 && g.wait > 0. {
                ease((0.24 - g.wait) / 0.24)
            } else {
                0.
            };
            let cy = if toss {
                130. + bob + 22. * grip.open - 7. * (grip.age * 19.).sin() * release.powi(4)
            } else {
                130. + bob + 12. * kick - 12. * hop + strain
            };
            let cy = (cy - 18. * handoff) * catch + last_center.y * (1. - catch);
            let cloud_x = cloud_x + (grip.center - cloud_x) * handoff;
            let stretch = 0.12 * kick + 0.09 * hop;
            let flap = if active {
                (t * 12.).sin() * 0.48 + (t * 25.).sin() * 0.34 * joy - 0.55 * kick
            } else {
                0.
            };
            if let Some(pose) = pinch {
                c.motion.anchor = grip.center;
                let begin = c.items.len();
                pose.cloud(&mut c, grip.center, bob);
                // A fast Durian drop can interrupt any reaction. Keep the
                // actual rendered pose, including partially turned gloves.
                last_pose.clear();
                for (sprite, tr) in &c.items[begin..] {
                    if tr.translation.y > 115.
                        && sprite
                            .custom_size
                            .is_some_and(|size| size.max_element() >= 26.)
                    {
                        let mut local = *tr;
                        local.translation.x -= grip.center;
                        last_pose.push((sprite.clone(), local));
                    }
                }
            } else {
                for side in [-1., 1.] {
                    let mut wing = Sprite::from_image(a.wing.clone());
                    wing.flip_x = side > 0.;
                    wing.color = color(WHITE, (1. - handoff) * catch);
                    let tip = Vec2::from_angle(flap).rotate(vec2(12., 14.));
                    c.put(
                        wing,
                        cloud_x + side * (53. * (1. + stretch) + tip.x),
                        cy + 1. - tip.y,
                        38.,
                        49.,
                        side * flap,
                    );
                }
                let face = if g.page == Pause {
                    &a.cloud[0]
                } else if release > 0.20 {
                    &a.expressions[k]
                } else if joy > 0.16 {
                    &a.cloud[3]
                } else if g.motion && Actor::Hud(12).blinking(t) {
                    &a.cloud[1]
                } else if k >= 8 || k == 7 {
                    &a.expressions[k]
                } else {
                    &a.cloud[0]
                };
                let blend = ease(catch / 0.55);
                let mut body = Sprite::from_image(face.clone());
                body.color = color(WHITE, blend);
                let size = 0.86 + 0.14 * catch;
                c.put(
                    body,
                    cloud_x,
                    cy - 5.8,
                    133. * (1. + stretch) * size,
                    127. * (1. - stretch) * size,
                    0.,
                );
                if blend < 1. {
                    for (sprite, local) in last_pose.iter() {
                        let mut sprite = sprite.clone();
                        sprite
                            .color
                            .set_alpha(sprite.color.alpha() * (1. - blend * blend));
                        let mut tr = *local;
                        tr.translation.x += grip.center;
                        tr.translation.z = c.items.len() as f32 * 0.1;
                        c.items.push((sprite, tr));
                    }
                }
            }
            if pinch.is_none() && active && k >= 8 && grip.ready > 0.6 {
                for s in [-1., 1.] {
                    let x = cloud_x + s * 43.;
                    let y = cy + 3. + (t * 7. + s).sin() * 2.;
                    c.sparkle(x, y, 10., AQUA, s * 0.35);
                    for j in 0..2 {
                        c.put(
                            Sprite::from_color(color(AQUA, 0.9), Vec2::ONE),
                            cloud_x + s * (58. + j as f32 * 6.),
                            cy - 31. + j as f32 * 7. + strain,
                            2.5,
                            9.,
                            -s * (0.38 + j as f32 * 0.38),
                        );
                    }
                }
            }
            c.reactions(&g, grip.center, cy, active);
            if joy > 0. {
                for i in 0..12 {
                    let ang = i as f32 * 2.4;
                    let v = Vec2::from_angle(ang);
                    c.sparkle(
                        cloud_x + v.x * (55. + 45. * (1. - joy)),
                        cy + v.y * (37. + 30. * (1. - joy)),
                        (14. + (g.combo.min(5) as f32) * 3.) * joy,
                        [GOLD, WHITE, 0xff96df][i % 3],
                        ang + t * 3.,
                    );
                }
            }
            if g.guide
                && g.page == Play
                && grip.ready > 0.
                && !pinch.is_some_and(|pose| pose.kind >= 4 && !pose.holding)
            {
                let pile = if g.mode == PRACTICE {
                    &[][..]
                } else {
                    &g.balls[..]
                };
                let base = Shape::new(g.now, 0.).landing(g.x, pile).min(640.);
                let wave = (t * 5.).sin();
                let size = (R[g.now] * 1.7 + 24.).min(92.) + 3. * wave;
                c.img(&a.ring, g.x, base - 5., size, size * 0.29);
                for y in (225..(base - 29.) as i32).step_by(14) {
                    let y = y as f32 + (t * 34.).rem_euclid(14.);
                    c.boxy(g.x, y, 6., 11., AQUA, 0.15);
                    c.boxy(g.x, y, 2., 9., AQUA, 0.93);
                }
                if base > 254. {
                    for side in [-1., 1.] {
                        let y = base - 31. + wave * 3.;
                        let x = g.x + side * size * 0.33;
                        c.boxy(x, y, 2., 15., GOLD, 1.);
                        for j in 0..6 {
                            c.boxy(x, y + 7. + j as f32, (6 - j) as f32 * 1.55, 1.5, GOLD, 1.);
                        }
                    }
                }
            }
            let swing = (grip.open.clamp(0., 1.) * std::f32::consts::PI)
                .sin()
                .powi(2)
                * grip.star_weight();
            let shoulder_at = |side: f32| {
                vec2(
                    cloud_x + side * (47. - 7. * grip.open) * (1. + stretch),
                    cy + 22. + 9. * swing,
                )
            };
            if g.page == Play && pinch.is_none() {
                for side in [-1., 1.] {
                    let shoulder = shoulder_at(side);
                    let wrist = grip.wrist(side, bob + strain, shoulder) + hand_shift(side);
                    c.sleeve(shoulder, wrist, side, 1., ease(catch / 0.4));
                }
            }
            if let Some(pose) = pinch {
                // Larger fruit are drawn inside the two-handed cradle.
                if pose.holding && pose.kind < 3 {
                    let k = pose.kind;
                    c.fruit(
                        k,
                        grip.center,
                        HOLD_Y[k] + bob - 4. + play * 4.,
                        HAND_SIZE[k],
                        0.,
                        0.,
                        Actor::Hud(11),
                        false,
                        false,
                    );
                }
            } else if g.page == Play && grip.ready > 0. {
                let size = Grip::size(g.now) * grip.ready * catch;
                c.fruit(
                    g.now,
                    grip.center,
                    HOLD_Y[g.now] + bob + strain - 8. * (1. - grip.ready),
                    size,
                    pulse * 0.07 - [0., 0., 0.49, 0., 0., -0.45, 0.55, -0.65, 0.3, 0.12, 0.][g.now],
                    0.,
                    Actor::Hud(11),
                    false,
                    false,
                )
            }
            for b in &g.balls {
                if let Some(pose) = pinch
                    && g.pinch.is_some_and(|drop| drop.id == b.id)
                {
                    pose.trail(&mut c, b.p, b.age);
                    if pose.kind == 4 && b.age < 0.67 {
                        for side in [-1., 1.] {
                            // Two short sweeps connect the throwing palms to the apex.
                            let fade = (1. - (b.age - 0.48).abs() * 3.).clamp(0., 1.);
                            for layer in [0., 1.] {
                                let mut last = vec2(b.p.x + side * (34. + layer * 7.), b.p.y + 6.);
                                for j in 1..=12 {
                                    let u = j as f32 / 12.;
                                    let tip = vec2(
                                        b.p.x + side * (34. + layer * 7. + 26. * (2. * u - u * u)),
                                        b.p.y + 6. + u * 34. + u * u * 8.,
                                    );
                                    let mid = (last + tip) * 0.5;
                                    c.put(
                                        Sprite::from_color(
                                            color(WHITE, fade * (1. - u * 0.7)),
                                            Vec2::ONE,
                                        ),
                                        mid.x,
                                        mid.y,
                                        last.distance(tip) + 0.6,
                                        1.35,
                                        -(tip - last).to_angle(),
                                    );
                                    last = tip;
                                }
                            }
                            for i in 0..8 {
                                let u = (b.age * 2. + i as f32 / 8.).fract();
                                let x =
                                    b.p.x + side * (32. + 22. * (u * std::f32::consts::PI).sin());
                                let y = b.p.y + u * 56.;
                                c.sparkle(
                                    x,
                                    y,
                                    if i % 3 == 0 { 13. } else { 5. },
                                    if i % 2 == 0 { GOLD } else { WHITE },
                                    t + u,
                                );
                            }
                        }
                    }
                }
                let rising_star = b.k == 4 && b.dropped && b.v.y < 0.;
                // Match the palm size at release, then reach the collision
                // diameter above the rim. Keep the same pivot on touchdown.
                let held = HAND_SIZE[b.k];
                let start = held / (a.dims[b.k].x * a.dims[b.k].y).sqrt() / shape::art_scale(b.k);
                let ready = if b.dropped {
                    ease((b.p.y - HOLD_Y[b.k]) / 63.)
                } else {
                    1.
                };
                let pop = if g.motion && !b.dropped && b.age < 0.25 {
                    (b.age * std::f32::consts::PI / 0.25).sin() * 0.055
                } else {
                    0.
                };
                let scale = start + (1. - start) * ready + pop;
                let pull = if active {
                    juice::attraction(&g, b)
                } else {
                    Vec2::ZERO
                };
                let jolt = if active { juice::wobble(&g, b) } else { 0. };
                let squash = if active {
                    let fall = if b.dropped {
                        (b.v.y.abs() / 860.).min(1.)
                    } else {
                        0.
                    };
                    let land = (1. - b.bounce / 0.26).clamp(0., 1.);
                    b.bounce * 0.61 * (land * 9.5).sin() + jolt * 0.045 - 0.105 * fall
                        + 0.091 * (pull.x.abs() - pull.y.abs())
                } else {
                    0.
                };
                c.fruit(
                    b.k,
                    b.p.x + pull.x * 3.,
                    b.p.y + bob * (1. - ready) + pull.y * 3. - jolt.abs() * 3.,
                    R[b.k] * 2. * scale,
                    -b.angle() + jolt * 0.085,
                    squash,
                    Actor::Ball(b.id),
                    rising_star || b.bounce > 0. || g.chain > 0.48,
                    b.terrified(),
                );
                if g.motion && b.v.y > 155. {
                    for i in 0..5 {
                        let u = (b.age * 3. + i as f32 / 5.).fract();
                        let x =
                            b.p.x + (if i % 2 == 0 { 1. } else { -1. }) * R[b.k] * (0.65 + 0.4 * u);
                        c.sparkle(
                            x,
                            b.p.y - R[b.k] - u * 47.,
                            (1. - u) * 12.,
                            if i % 2 == 0 { AQUA } else { GOLD },
                            u * 3.,
                        );
                    }
                }
            }
            if g.page == Play && pinch.is_none() {
                for side in [-1., 1.] {
                    let pos = grip.palm(side, bob + strain) + hand_shift(side);
                    let wrist =
                        grip.wrist(side, bob + strain, shoulder_at(side)) + hand_shift(side);
                    let (style, mut angle) = grip.fingers(side);
                    if grip.to < 3 && side > 0. {
                        angle += (1.86 - angle) * handoff;
                    }
                    let star = grip.star_weight();
                    let spread = grip.star_spread();
                    let texture = if star >= 0.5 {
                        &a.toss_gloves[(spread * (a.toss_gloves.len() - 1) as f32).round() as usize]
                    } else {
                        &a.gloves[style]
                    };
                    let mut hand = Sprite::from_image(texture.clone());
                    hand.flip_x = side > 0.;
                    hand.flip_y = star < 0.5 && style == 1;
                    let scale = [0.94, 1., 0.97, 1.21, 0.94][style]
                        * ease(catch / 0.45)
                        * (1. + grip.open * 0.06)
                        + 0.035 * spread;
                    c.put(
                        Sprite::from_image(a.gloves[5].clone()),
                        wrist.x,
                        wrist.y,
                        16. * scale,
                        26. * scale,
                        -(pos - wrist).to_angle(),
                    );
                    c.put(hand, pos.x, pos.y, 48. * scale, 48. * scale, angle);
                }
            }
            c.effects(&g, hud, risk, active);
            if g.page == Pause {
                c.boxy(360., 360., 720., 720., 0x150529, 0.27);
                c.img(&a.bg[5], 360., 360., 720., 720.);
                c.text(
                    &format!("Current Score: {}", score(g.score)),
                    360.,
                    260.,
                    16.,
                    WHITE,
                );
                c.fruit(
                    g.next,
                    337.,
                    574.,
                    43.,
                    0.,
                    0.,
                    Actor::Hud(11),
                    false,
                    false,
                )
            }
        }
        End => {
            if g.mode == 1 && g.time >= 60. || g.won {
                c.boxy(360., 264., 270., 30., 0x39275d, 1.);
                c.text(
                    if g.won {
                        "Double Durian!"
                    } else {
                        "Time's up!"
                    },
                    360.,
                    262.,
                    22.,
                    WHITE,
                )
            }
            c.text(
                &score(g.score),
                360.,
                342.,
                if g.score > 9999 { 35. } else { 43. },
                GOLD,
            );
            if g.record {
                c.text("NEW BEST!", 360., 378., 18., GOLD);
                for x in [300., 420.] {
                    c.sparkle(x, 378., 21. + pulse * 3., GOLD, 0.)
                }
            }
            c.text(&score(g.best(2).0.max(g.score)), 493., 414., 16., WHITE);
            c.text(&NAMES[g.top].to_uppercase(), 434., 449., 14., GOLD);
            c.fruit(g.top, 511., 449., 25., 0., 0., Actor::Rank(0), false, false);
            c.text(&g.count.to_string(), 500., 484., 18., WHITE)
        }
        Board => {
            let (s, k) = g.best(g.tab);
            let mut place = 1;
            for (i, val) in [4120, 3980, 3850, 3440, 3210, 2980].iter().enumerate() {
                if *val > s {
                    place += 1
                }
                c.fruit(
                    [10, 10, 10, 9, 9, 8][i],
                    435.,
                    288. + i as f32 * 45.,
                    29.,
                    0.,
                    0.,
                    Actor::Rank(i as u32),
                    false,
                    false,
                )
            }
            c.text(
                &if s == 0 {
                    "--".into()
                } else {
                    format!("#{}", place)
                },
                184.,
                566.,
                19.,
                GOLD,
            );
            if s > 0 {
                c.fruit(k, 435., 566., 29., 0., 0., Actor::Rank(6), false, false)
            }
            c.text(&score(s), 534., 566., 18., GOLD);
            c.text("LOCAL SCORES", 360., 615., 12., AQUA)
        }
        Options => {
            c.boxy(360., 360., 720., 720., 0x16092c, 0.86);
            c.text("OPTIONS", 360., 192., 49., AQUA);
            for (i, (s, v)) in [
                ("SOUND", g.sound),
                ("ANIMATION", g.motion),
                ("DROP GUIDE", g.guide),
                ("BACK", false),
            ]
            .iter()
            .enumerate()
            {
                let y = 290. + 65. * i as f32;
                c.boxy(360., y, 280., 46., 0x59467f, 0.94);
                c.text(
                    &if i == 3 {
                        s.to_string()
                    } else {
                        format!("{}     {}", s, if *v { "ON" } else { "OFF" })
                    },
                    360.,
                    y,
                    21.,
                    WHITE,
                )
            }
        }
    }
    if g.page != Help
        && let Some(&(x, y, w, h)) = buttons(g.page).get(g.sel)
    {
        if g.motion {
            let u = (t * 0.48).fract();
            let sweep = (u * 1.6).min(1.);
            let pos = vec2(x + (sweep - 0.5) * w, y - h * 0.5);
            let flash = (sweep * std::f32::consts::PI).sin().max(0.);
            if flash > 0.02 {
                c.gleam(pos, flash * 14., AQUA, t);
                c.boxy(pos.x, pos.y, 30. * flash, 1., WHITE, flash * 0.85);
            }
        }
        if g.sel > 0 || g.page == Options {
            if g.page != Options {
                let (x0, y0, w0, h0) = buttons(g.page)[0];
                c.boxy(x0, y0, w0 + 5., h0 + 4., 0x190f36, 0.46)
            }
            c.img(
                if g.page == Mode && g.sel < 4 {
                    &a.card_frame
                } else {
                    &a.frame
                },
                x,
                y,
                w + 4.,
                h + 3.,
            );
            c.sparkle(x - w / 2. - 6., y, 18. + pulse * 4., AQUA, 0.)
        } else {
            c.sparkle(x + w / 2. - 2., y - h / 2. + 2., 11. + pulse * 6., AQUA, 0.)
        }
    }
    if g.motion && !matches!(g.page, Options | Roster | Pause) {
        if matches!(g.page, Title | Play) {
            for i in 0..108 {
                let f = i as f32;
                let seed = (f * 73.17).sin().abs() * 4173.;
                let (x, y) = if g.page == Title {
                    (
                        if i % 2 == 0 { 20. } else { 580. } + (seed % 117.),
                        38. + (f * 129.7) % 480.,
                    )
                } else {
                    match i % 4 {
                        0 => (18. + seed % 219., 168. + f * 11.7 % 25.),
                        1 => (555. + seed % 144., 275. + f * 17.9 % 285.),
                        2 => (17. + seed % 135., 486. + f * 37.3 % 160.),
                        _ => (269. + seed % 181., 17. + f * 21.5 % 63.),
                    }
                };
                let v = (0.5 + 0.5 * (t * (1.8 + f % 4. * 0.46) + seed).sin()).powi(3);
                let hue = [AQUA, GOLD, 0xffa7e7, WHITE][(i + i / 4) % 4];
                if v > 0.04 {
                    let pos = vec2(x + 3. * (t * 0.8 + f).sin(), y + 6. * (t + f).cos());
                    let size = (7. + f % 5. * 3.) * v * (1. + power * 0.85);
                    if i % 3 == 0 {
                        c.gleam(pos, size, hue, t * 0.45 + f);
                    } else {
                        c.sparkle(pos.x, pos.y, size, hue, 0.45 * (t + seed).sin());
                    }
                }
            }
        }

        for (x, y) in [
            (62., 89.),
            (625., 363.),
            (138., 512.),
            (585., 503.),
            (229., 33.),
        ] {
            let v = (t * 2. + x * 0.7).sin().max(0.);
            if v > 0.05 {
                c.sparkle(x, y, v * 12., if x > 300. { AQUA } else { GOLD }, 0.)
            }
        }
    }
    if g.motion && g.page != Play {
        c.menu_glints(&g, &focus);
    }
    if active {
        let shake =
            g.fx.iter()
                .filter(|f| f.k >= 7)
                .map(|f| (1. - f.age / 0.23).max(0.) * (f.k - 5) as f32)
                .fold(0., f32::max);
        if shake > 0. {
            let offset = vec3((t * 93.).sin(), (t * 73.).cos(), 0.) * shake * 0.75;
            for (_, tr) in &mut c.items {
                tr.translation += offset;
            }
            c.boxy(360., 360., 740., 740., 0x241044, 1.);
            c.items.last_mut().unwrap().1.translation.z = -1.;
        }
    }
    let mut items = c.items.into_iter();
    for (mut s, mut tr, mut vis) in &mut pool {
        if let Some((sprite, tf)) = items.next() {
            *s = sprite;
            *tr = tf;
            *vis = Visibility::Visible
        } else {
            *vis = Visibility::Hidden
        }
    }
    for (s, tr) in items {
        cmd.spawn((s, tr, Layer));
    }
}

#[cfg(test)]
mod hand_tests {
    use super::*;
    #[test]
    fn water_apple_sequence_tracks_real_contact() {
        check_pinch_sequence(0);
    }
    #[test]
    fn lychee_kiss_tracks_real_contact() {
        check_pinch_sequence(1);
    }
    #[test]
    fn snake_fruit_fist_pump_tracks_real_contact() {
        check_pinch_sequence(2);
    }
    #[test]
    fn passion_fruit_binoculars_track_real_contact() {
        check_pinch_sequence(3);
    }
    #[test]
    fn passion_fruit_stays_cradled_until_input_and_yields_to_star() {
        let mut g = Game::default();
        g.start();
        g.now = 3;
        g.next = 4;
        for tick in 0..180 {
            let pose = PinchPose::current(&g, tick as f32 / 60.).unwrap();
            assert!(pose.holding && pose.frame < 2);
        }
        g.drop_ball();
        assert_eq!(PinchPose::current(&g, 0.).unwrap().frame, 2);
        for _ in 0..48 {
            g.step(1. / 120.);
        }
        g.drop_ball();
        assert_eq!(g.pinch.unwrap().kind, 4);
        assert_eq!(g.balls.last().unwrap().k, 4);
        assert!(g.balls.last().unwrap().v.y < 0.);
    }
    #[test]
    fn star_visits_all_poses_and_cheers_only_after_contact() {
        let mut g = Game::default();
        g.start();
        g.now = 4;
        g.next = 5;
        let mut seen = [false; 12];
        for t in [0., 1.] {
            seen[PinchPose::current(&g, t).unwrap().frame] = true;
        }
        g.drop_ball();
        for _ in 0..300 {
            if let Some(pose) = PinchPose::current(&g, 0.) {
                assert_eq!(pose.frame >= 10, pose.landing.is_some());
                seen[pose.frame] = true;
            }
            g.step(1. / 120.);
        }
        assert!(seen.into_iter().all(|v| v));
        assert!(g.pinch.is_none());
    }
    #[test]
    fn mangosteen_brush_starts_on_impact() {
        check_landing_reaction(5);
    }
    #[test]
    fn dragon_fruit_push_and_nap_follow_contact() {
        check_landing_reaction(6);
    }
    #[test]
    fn mango_slips_then_pumps_on_landing() {
        check_landing_reaction(7);
    }
    #[test]
    fn papaya_wipes_brow_after_touchdown() {
        check_landing_reaction(8);
    }
    #[test]
    fn jackfruit_rests_after_heavy_impact() {
        check_landing_reaction(9);
    }
    fn check_landing_reaction(kind: usize) {
        let mut g = Game::default();
        g.start();
        g.now = kind;
        g.next = 10;
        let mut seen = [false; 12];
        for t in [0., 1., 2.4] {
            assert_eq!(PinchPose::current(&g, t).unwrap().frame, 0);
        }
        seen[0] = true;
        g.drop_ball();
        for _ in 0..300 {
            if let Some(pose) = PinchPose::current(&g, 0.) {
                assert_eq!(pose.frame >= 5, pose.landing.is_some());
                seen[pose.frame] = true;
            }
            g.step(1. / 120.);
        }
        assert!(seen.into_iter().all(|v| v));
        assert!(g.pinch.is_none());
    }
    fn check_pinch_sequence(kind: usize) {
        let mut g = Game::default();
        g.start();
        g.now = kind;
        g.next = 4;
        let mut seen = [false; 12];
        for t in [0., 0.8, 1.4, 2.4] {
            seen[PinchPose::current(&g, t).unwrap().frame] = true;
        }
        g.drop_ball();
        for _ in 0..225 {
            let w = PinchPose::current(&g, 0.).unwrap();
            if g.pinch.is_none() {
                assert!(w.holding && w.kind == 4);
            } else {
                assert_eq!(w.kind, kind);
                seen[w.frame] = true;
                assert_eq!(w.frame >= 8, w.landing.is_some());
            }
            g.step(1. / 120.);
        }
        assert!(seen.into_iter().all(|v| v));
        assert!(g.pinch.is_none());
    }
    #[test]
    fn merge_starts_clap_and_next_drop_interrupts_it() {
        let mut g = Game::default();
        g.start();
        g.now = 0;
        g.next = 1;
        g.spawn(0, g.x, 629.);
        g.drop_ball();
        for _ in 0..100 {
            g.step(1. / 120.);
        }
        assert_eq!(g.balls.len(), 1);
        assert_eq!(g.balls[0].k, 1);
        let (_, p) = PinchPose::current(&g, 0.).unwrap().landing.unwrap();
        assert!(p.y < 620.);
        g.drop_ball();
        let drop = g.pinch.unwrap();
        assert_eq!(drop.kind, 1);
        assert!(drop.contact.is_none());
    }
    #[test]
    fn star_toss_has_mirrored_wrists_and_a_smooth_return() {
        let mut g = Game::default();
        g.start();
        g.now = 4;
        g.next = 4;
        let start = Grip::pose(&g).palm(-1., 0.);
        let mut previous = start;
        g.drop_ball();
        for step in 0..=154 {
            let pose = Grip::pose(&g);
            let left = pose.palm(-1., 0.);
            let right = pose.palm(1., 0.);
            assert!((left.x + right.x - 2. * pose.center).abs() < 0.001);
            assert!(left.distance(previous) < 12.);
            assert!(left.x < pose.center - 28.);
            if step == 56 {
                assert!(pose.star_spread() > 0.99);
                for side in [-1., 1.] {
                    let palm = pose.palm(side, 0.);
                    let wrist = pose.wrist(side, 0., vec2(pose.center + side * 40., 174.));
                    assert!(wrist.y > palm.y + 9.);
                    assert_eq!(pose.fingers(side).0, 0);
                }
            }
            previous = left;
            g.step(1. / 120.);
        }
        assert!(previous.distance(start) < 0.1);
    }
    #[test]
    fn cuffs_stay_connected_during_every_handoff() {
        for from in 0..11 {
            for to in 0..11 {
                for step in 0..=20 {
                    let ready = step as f32 / 20.;
                    let pose = Grip {
                        center: 360.,
                        open: 1. - ready,
                        ready,
                        from,
                        to,
                        kind: from,
                        age: 0.,
                    };
                    for side in [-1., 1.] {
                        let shoulder = vec2(360. + 47. * side, 157.);
                        let wrist = pose.wrist(side, 0., shoulder);
                        assert!(wrist.distance(pose.palm(side, 0.)) <= 10.001);
                        let (style, angle) = pose.fingers(side);
                        assert!(style < 5 && angle.is_finite());
                    }
                }
            }
        }
    }
    #[test]
    fn grip_opens_at_the_release_point_then_catches_next_fruit() {
        for x in [206., 360., 514.] {
            let mut g = Game::default();
            g.start();
            g.now = 0;
            g.next = 3;
            g.x = x;
            let hold = Grip::pose(&g);
            assert_eq!(hold.ready, 1.);
            g.drop_ball();
            g.x = 720. - x;
            for _ in 0..12 {
                g.step(1. / 120.);
            }
            let release = Grip::pose(&g);
            assert!((release.center - x).abs() < 0.01);
            assert!(release.open > 0.9 && release.ready == 0.);
            assert!(release.palm(1., 0.).x > hold.palm(1., 0.).x + 20.);
            for _ in 0..36 {
                g.step(1. / 120.);
            }
            let caught = Grip::pose(&g);
            assert_eq!(caught.center, g.x);
            assert_eq!(caught.ready, 1.);
            assert_eq!(caught.open, 0.);
        }
    }
}
