use super::*;
#[derive(Default)]
pub(crate) struct Focus {
    key: Option<(Page, usize, usize)>,
    since: f32,
    entered: f32,
}
impl Focus {
    pub fn update(&mut self, g: &Game, t: f32) {
        let key = (g.page, g.sel, g.tab);
        if self.key != Some(key) || !g.motion {
            if self.key.map(|k| k.0) != Some(g.page) || !g.motion {
                self.entered = t;
            }
            self.since = t;
            self.key = Some(key);
        }
    }
    fn spring(&self, t: f32) -> f32 {
        let u = ((t - self.since) * 2.).clamp(0., 1.);
        (u * 8.).sin() * (1. - u).powi(2)
    }
}
impl Canvas<'_> {
    pub(super) fn illustrations(&mut self, g: &Game, focus: &Focus) {
        let t = self.clock.unwrap_or_default();
        let age = t - focus.entered;
        let cycle = age.rem_euclid(3.2);
        for (i, &(page, k, center, size)) in self.art.illustrations.iter().enumerate() {
            if page != g.page {
                continue;
            }
            let mut p = center;
            let mut scale = 1.;
            let mut angle = 0.;
            let mut squash = 0.;
            let mut falling = false;
            let mut cheer = false;
            if g.motion {
                let phase = i as f32 * 1.72 + t * 2.5;
                let wave = phase.sin();
                if page == Mode {
                    let card = (p.x > 360.) as usize + 2 * (p.y > 360.) as usize;
                    let selected = g.sel == card;
                    let hop = if selected { focus.spring(t) } else { 0. };
                    let amp = if selected { 1. } else { 0.48 };
                    p.y -= wave * amp * 3. + hop * 7.;
                    angle = wave * amp * 0.074;
                    scale += hop * 0.09 + amp * 0.024 * phase.cos();
                    if card == 1 {
                        p.x += phase.cos() * 3.;
                    }
                    if card == 2 {
                        p.y -= 3. * amp * wave.max(0.).powi(3);
                    }
                    cheer = hop > 0.23;
                } else if i < 11 {
                    let u = (age * 2.6 - i as f32).rem_euclid(12.);
                    if u < 1. {
                        let pop = (u * std::f32::consts::PI).sin();
                        p.y -= 6. * pop;
                        scale += 0.10 * pop;
                        self.glow(p, 1.7 * size, GOLD, 0.55 * pop);
                        self.sparkle(p.x + size * 0.36, p.y - size * 0.32, 15. * pop, GOLD, u);
                    }
                    angle = wave * 0.034;
                } else if center == vec2(138., 266.) {
                    let drop = ((cycle - 0.22) / 0.7).clamp(0., 1.);
                    p.y = 231. + 43. * drop * drop;
                    scale = ease(cycle / 0.22) * (1. - ease((cycle - 1.7) / 0.3));
                    falling = drop > 0. && drop < 1.;
                    let hit = ((cycle - 0.92) / 0.36).clamp(0., 1.);
                    squash = 0.27 * (hit * 6.28).sin() * (1. - hit);
                    if hit > 0. && hit < 1. {
                        self.gleam(vec2(156., 277.), 14. * (1. - hit), GOLD, hit);
                    }
                } else if center.y == 289. {
                    let join = ease((cycle - 1.05) / 0.45);
                    p.x += (311. - p.x) * join;
                    scale = 1. - join + ease((cycle - 2.45) / 0.5);
                    angle = (311. - center.x) * join * 0.018;
                } else if center.x == 418. {
                    let pop = ((cycle - 1.45) / 0.56).clamp(0., 1.);
                    scale = 1. + 0.17 * (pop * 6.28).sin() * (1. - pop);
                    cheer = pop > 0. && pop < 1.;
                    if cheer {
                        self.glow(p, 112., GOLD, 0.8 * (1. - pop));
                    }
                } else if center.y < 285. || k == 10 {
                    p.y += wave * 2.5;
                    angle = 0.055 * wave;
                }
            }
            if scale < 0.01 {
                continue;
            }
            let d = self.art.dims[k];
            self.fruit(
                k,
                p.x,
                p.y,
                size * scale * (d.x * d.y).sqrt() / d.max_element(),
                angle,
                squash,
                Actor::Hud(i as u32),
                cheer,
                falling,
            );
        }
        if g.motion && g.page == Help {
            let u = ((cycle - 1.38) / 0.42).clamp(0., 1.);
            if u > 0. && u < 1. {
                self.gleam(
                    vec2(311. + 98. * u, 289. - 8. * (u * 3.14).sin()),
                    23. * (u * 3.14).sin(),
                    GOLD,
                    u * 3.,
                );
            }
        }
    }

    pub(super) fn menu_glints(&mut self, g: &Game, focus: &Focus) {
        let t = self.clock.unwrap();
        let age = t - focus.entered;
        // Keep glints on existing artwork and in the gutters, clear of body text.
        let anchors: &[(f32, f32)] = match g.page {
            Mode => &[
                (119., 73.),
                (140., 50.),
                (573., 68.),
                (601., 80.),
                (586., 101.),
                (168., 413.),
                (158., 433.),
                (321., 410.),
                (405., 420.),
                (428., 486.),
                (553., 451.),
                (508., 188.),
            ],
            Help => &[
                (150., 50.),
                (169., 38.),
                (170., 115.),
                (580., 66.),
                (584., 96.),
                (442., 253.),
                (553., 284.),
                (623., 284.),
                (581., 599.),
            ],
            Board => &[
                (143., 74.),
                (168., 57.),
                (151., 137.),
                (573., 68.),
                (558., 142.),
                (168., 285.),
                (461., 287.),
                (159., 565.),
            ],
            End => &[
                (175., 66.),
                (528., 54.),
                (175., 201.),
                (543., 192.),
                (306., 378.),
                (420., 378.),
                (443., 307.),
            ],
            Pause => &[
                (249., 201.),
                (262., 184.),
                (253., 259.),
                (467., 256.),
                (264., 270.),
            ],
            Options => &[(223., 192.), (497., 192.), (359., 228.)],
            Title => &[(212., 517.), (507., 517.)],
            Roster => &[
                (65., 88.),
                (649., 90.),
                (148., 139.),
                (401., 136.),
                (565., 143.),
                (59., 462.),
                (398., 441.),
                (648., 435.),
            ],
            Play => &[],
        };
        for (i, &(x, y)) in anchors.iter().enumerate() {
            let phase = t * (2.3 + (i % 4) as f32 * 0.38) + i as f32 * 2.42;
            let light = (0.5 + 0.5 * phase.sin()).powi(3);
            if light > 0.025 {
                self.gleam(vec2(x, y), light * 22., GOLD, phase.cos() * 0.55);
            }
        }
        if g.page != Title {
            let margin = match g.page {
                Help => 30.,
                Roster => 42.,
                Mode | Board | End => 109.,
                Pause => 23.,
                _ => 171.,
            };
            for i in 0..40 {
                let f = i as f32;
                let u = t * (1.6 + (f * 1.84) % 2.) + f * 3.47;
                let light = (0.5 + 0.5 * u.sin()).powi(3);
                if light < 0.05 {
                    continue;
                }
                let x = 10. + (f * 33.51) % (margin - 17.);
                let p = vec2(
                    if i % 2 == 0 { x } else { 720. - x },
                    33. + (f * 87.43) % 602. + 6. * (u * 0.4).sin(),
                );
                self.gleam(
                    p,
                    light * (7. + f % 9.),
                    [AQUA, GOLD, 0xff9dde][i % 3],
                    u * 0.32,
                );
            }
        }
        if g.page == Roster || g.page == Board {
            let n = if g.page == Roster { 12 } else { 6 };
            let u = (age * 1.65).rem_euclid(n as f32);
            let j = u.floor();
            let p = if g.page == Roster {
                vec2(106. + 169. * (j % 4.), 218. + 158. * (j / 4.).floor())
            } else {
                vec2(435., 288. + 45. * j)
            };
            let flash = (u.fract() * 3.14).sin();
            self.glow(
                p,
                if g.page == Roster { 134. } else { 57. },
                GOLD,
                flash * 0.36,
            );
            let r = if g.page == Roster { 49. } else { 16. };
            self.gleam(p + vec2(r, -r), flash * 20., GOLD, u);
        }
        if let Some(&(x, y, w, h)) = buttons(g.page).get(g.sel) {
            let u = ((t - focus.since) / 0.44).clamp(0., 1.);
            for side in [-1., 1.] {
                let edge = vec2(x + side * (w * 0.5 - 5.), y - side * (h * 0.5 - 3.));
                self.gleam(edge, 11. + 5. * (4. * t + side).sin(), AQUA, t);
                if u < 1. {
                    for j in 0..4 {
                        let angle = j as f32 * 1.57 + t * 0.4;
                        self.sparkle(
                            edge.x + angle.cos() * 26. * ease(u),
                            edge.y + angle.sin() * 22. * ease(u),
                            13. * (1. - u),
                            if j % 2 == 0 { GOLD } else { WHITE },
                            angle,
                        );
                    }
                }
            }
        }
    }
}
