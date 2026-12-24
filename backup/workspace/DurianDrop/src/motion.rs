use super::*;

// Glove centres in the 160 x 120 registration grid of the pose sheets.
// Coordinates follow anatomical hands, even when one passes the nose.
fn gloves(k: usize, i: usize) -> [Vec2; 2] {
    let pair = |x, y| [vec2(x, y), vec2(160. - x, y)];
    let both = |x, y, a, b| [vec2(x, y), vec2(a, b)];
    match (k, i) {
        (0..=2, 0..=4) => both(68., 80., 128., 92.),
        (0..=2, 5) => both(60., 88., 126., 92.),
        (0..=2, 6) => both(37., 90., 127., 84.),
        (0..=2, 7..=8) => pair(28., 81.),
        (0, 9) => pair(64., 74.),
        (0, 10) => pair(73., 74.),
        (1, 9) => both(35., 91., 102., 70.),
        (1, 10) => both(30., 90., 127., 71.),
        (1, 11) => pair(57., 68.),
        (2, 9) => both(42., 76., 136., 80.),
        (2, 10) => both(30., 88., 129., 42.),
        (2, 11) => both(30., 46., 122., 90.),
        (3, 0..=1) => pair(62., 96.),
        (3, 2) => pair(55., 92.),
        (3, 3..=7) => pair(30., 88.),
        (3, 8) => pair(59., 72.),
        (3, _) => pair(58., 53.),
        (4..=7, 0) | (4, 1) => pair(65., 95.),
        (4, 2..=5) => pair(44., 29.),
        (4, 6..=10) => pair(34., 82.),
        (5, 6) => both(59., 79., 119., 96.),
        (5, 7..=9) => both(102., 65., 120., 95.),
        (5, 10) => both(48., 92., 133., 62.),
        (5, 11) => both(49., 86., 111., 81.),
        (6, 1) => pair(51., 80.),
        (6..=8, 5) => pair(20., 49.),
        (6..=8, 6) => pair(44., 83.),
        (6, 7..=11) => both(53., 76., 60., 72.),
        (7, 1) => both(51., 96., 119., 90.),
        (7, 7 | 10) => both(32., 49., 127., 82.),
        (7, 8 | 9) => both(62., 80., 128., 80.),
        (7, 11) => both(32., 38., 118., 70.),
        (8, 0) => both(66., 93., 103., 94.),
        (8, 1) => pair(39., 91.),
        (8, 7) => both(52., 42., 125., 91.),
        (8, 8..=10) => both(39., 89., [103., 94., 111.][i - 8], [41., 39., 55.][i - 8]),
        (8, 11) => both(55., 39., 116., 86.),
        (9, 0) => pair(64., 86.),
        (9, 1) => pair(49., 83.),
        (9, 2..=5) => pair(42., 66.),
        (9, 6) => both(60., 43., 108., 81.),
        (9, 7..=10) => pair(52., 81.),
        (9, 11) => pair(72., 62.),
        (0 | 4, 11) => pair(29., 42.),
        _ => pair(31., 84.),
    }
    .map(|p| (p - vec2(80., 60.)) * 1.5)
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Track {
    key: Option<(usize, usize, bool)>,
    start: f32,
    span: f32,
    source: [Vec2; 2],
    palms: [Vec2; 2],
    pub(super) anchor: f32,
    last_anchor: f32,
    last_time: f32,
    factor: f32,
    angle: f32,
    offset: Vec2,
    at: Vec2,
    previous: (usize, usize),
    previous_hold: bool,
    wrist_start: [f32; 2],
    wrist_angle: [f32; 2],
    travel: f32,
    // Follow the moving targets in local space only. These survive a change
    // of gesture so even an interrupted stroke carries through the cut.
    drawn: [Vec2; 2],
    turn: [f32; 2],
    eye_line: f32,
    gaze: Vec2,
    cover: f32,
    ink: f32,
    previous_ink: f32,
}
fn glide(t: f32) -> f32 {
    const RAMP: f32 = 0.24;
    let a = t.min(1. - t);
    let d = if a < RAMP {
        a * a / (2. * RAMP)
    } else {
        a - RAMP * 0.5
    };
    let d = d / (1. - RAMP);
    if t < 0.5 { d } else { 1. - d }
}

fn body_scale(kind: usize, frame: usize) -> f32 {
    match kind {
        9 => 0.82,
        4 if frame >= 2 => 0.87,
        5 if frame > 0 => 0.91,
        _ => 1.,
    }
}
fn cel_dims(kind: usize) -> Vec2 {
    match kind {
        0..=3 => vec2(208., 150.),
        4 | 5 => vec2(208., 164.),
        6 => vec2(232., 160.),
        7 => vec2(216., 160.),
        8 => vec2(216., 162.),
        _ => vec2(184., 172.),
    }
}
impl Track {
    // Bridge the illustrated reaction into the separate wing-and-mitten rig.
    // Keep the actual ending pose when the player moves while catching.
    pub(super) fn catch(&self, time: f32) -> (f32, Vec2, [Vec2; 2]) {
        let u = if self.key.is_none() {
            1.
        } else {
            ease((time - self.last_time) / 0.24)
        };
        (u, self.at - Vec2::X * self.last_anchor, self.drawn)
    }
    fn advance(&mut self, pose: PinchPose, time: f32, center: Vec2, scale: f32) -> f32 {
        let (k, i) = (pose.kind, pose.frame);
        let key = (k, i, pose.holding);
        let mut goal = gloves(k, i).map(|p| p * scale);
        // The live fruit has its own pivot. Keep the gloves at its lower
        // corners, including while the cloud bobs above a heavy fruit.
        if pose.holding && k >= 3 && self.eye_line > 0. {
            let radius = [0., 0., 0., 24., 26., 24., 26., 26., 30., 30.][k];
            let height = HOLD_Y[k] + 7. - center.y - self.eye_line;
            goal = [vec2(-radius, height), vec2(radius, height)];
        }
        // Filter only the local pose. Player input must move the entire rig
        // immediately, even when a gesture starts on the same frame.
        self.at.x += self.anchor - self.last_anchor;
        self.last_anchor = self.anchor;
        if self.key != Some(key) {
            if let Some((old, frame, held)) = self.key {
                self.previous_hold = held;
                self.previous_ink = self.ink;
                self.wrist_start = self.wrist_angle;

                self.previous = (old, frame);
                self.source = self.palms;
                self.offset = (self.at - center).clamp_length_max(22.);
                self.travel = goal[0]
                    .distance(self.source[0])
                    .max(goal[1].distance(self.source[1]));
                self.span = if pose.holding {
                    if held && old == k { 0.21 } else { 0.30 }
                } else if pose.landing.is_some() {
                    let ends = LANDING_TIMES[k];
                    let n = i + ends.len() - 12;
                    let begin = if n == 0 { 0. } else { ends[n - 1] };
                    let available = (ends[n] - begin) / REACTION_RATE[k];
                    (0.14 + self.travel * 0.0015).min(available * 0.99)
                } else {
                    match (k, i) {
                        (4, 2) => 0.285,
                        (4, 6) => 0.238,
                        (0..=2, 3) => 0.062,
                        (0..=2, 4) => 0.070,
                        (0..=2, 5) => 0.105,
                        (0..=2, 6) => 0.14,
                        (3, 2..=6) => 0.089,
                        (4, 3..=5 | 7..=9) => 0.058,
                        _ => (0.12 + self.travel * 0.00087).min(0.18),
                    }
                };
                self.start = time;
            }
            self.key = Some(key);
        }
        let t = if self.span == 0. {
            1.
        } else {
            ((time - self.start) / self.span).clamp(0., 1.)
        };
        // A short acceleration and braking interval leaves a long, even
        // middle stroke so a fast sweep does not jump through its midpoint.
        let u = glide(t);
        let target = center + self.offset * (1. - u);
        let dt = (time - self.last_time).max(0.);
        let follow = if self.span == 0. {
            1.
        } else {
            1. - (-dt * 32.).exp()
        };
        self.at = self.at.lerp(target, follow);
        self.last_time = time;
        for (j, to) in goal.into_iter().enumerate() {
            let from = self.source[j];
            let bend = (std::f32::consts::PI * u).sin() * from.distance(to).min(100.);
            // Sweep around the cheeks on lifts. Give short sideways gestures a low arc.
            let side = j as f32 * 2. - 1.;
            let arc = if k == 4 && (i == 2 || i == 6) {
                0.27
            } else {
                0.13
            };
            self.palms[j] = from.lerp(to, u) + vec2(side * arc, 0.065) * bend;
            // Each drawing is already in perspective. Animate the small
            // wrist tilt between poses, not the bearing of the entire arm.
            let tilt = match (k, i) {
                (0..=2, 1) if j == 1 => 0.18,
                (0..=2, 3) if j == 0 => -0.09,
                (0..=2, 6) => -0.30,
                (0, 10) => -0.31,
                (3, 2) => -0.57,
                (4, 2..=5) => 0.04,
                (4, 8..=10) => 0.21,
                (5, 6) if j == 0 => -0.34,
                (5, 7..=9) if j == 0 => -0.5,
                (6, 7..=11) => {
                    if j == 0 {
                        -0.36
                    } else {
                        0.36
                    }
                }
                (7, 1) if j == 0 => -0.38,
                (7, 8..=9) if j == 0 => -0.32,
                (8, 8) if j == 1 => -0.12,
                (8, 9) if j == 1 => -0.49,
                (8, 10) if j == 1 => 0.32,
                (9, 1) => -0.38,
                (9, 7..=10) => -0.47,
                _ => 0.,
            };
            let angle = side * tilt;
            self.wrist_angle[j] = self.wrist_start[j] + ease(t) * (angle - self.wrist_start[j]);
            let lag = if self.span == 0. {
                1.
            } else {
                1. - (-dt * 36.).exp()
            };
            // Limit the visible jump after a missed refresh. Any remainder
            // stays in the target, so the hands catch up on following frames.
            let step = (self.palms[j] - self.drawn[j]) * lag;
            self.drawn[j] = if self.span == 0. {
                self.palms[j]
            } else {
                self.drawn[j] + step.clamp_length_max((dt * 980.).clamp(1., 15.))
            };
            self.turn[j] += (self.wrist_angle[j] - self.turn[j]) * lag;
        }
        u
    }
}

impl Canvas<'_> {
    pub(super) fn sleeve(
        &mut self,
        shoulder: Vec2,
        wrist: Vec2,
        side: f32,
        scale: f32,
        alpha: f32,
    ) {
        let reach = wrist - shoulder;
        let length = reach.length();
        if length < 0.1 || scale <= 0. || alpha <= 0. {
            return;
        }
        let tangent = reach / length;
        let normal = vec2(-tangent.y, tangent.x);
        // The elbow leads outward in screen space, even above the shoulder.
        let points = length / scale;
        let flex = (13. - (points - 25.).max(0.) * 0.21).clamp(3., 13.)
            * (1. - 0.45 * (tangent.x * side).max(0.));
        let bow = normal.dot(vec2(side * 0.85, 0.70)) * flex.min(points * 0.38);
        let row = (20. + bow / 0.75).round().clamp(0., 40.);
        let col = ((points - 12.) / 5.).round().clamp(0., 15.);
        let rise = (row - 20.) * 0.75;
        let mid = (wrist + shoulder) * 0.5 + normal * (rise * 0.5 * scale);
        let uv = vec2(col * 208., row * 72.);
        let mut sleeve = Sprite::from_image(self.art.arm.clone());
        sleeve.rect = Some(Rect::from_corners(uv, uv + vec2(208., 72.)));
        let width = 104. * length.max(9. * scale) / (12. + col * 5.);
        let angle = -tangent.to_angle();
        let mut shadow = sleeve.clone();
        shadow.color = color(0x331955, 0.22 * alpha);
        self.put(
            shadow,
            mid.x + 0.8 * scale,
            mid.y + 2.2 * scale,
            width,
            37. * scale,
            angle,
        );
        sleeve.color = color(WHITE, alpha);
        self.put(sleeve, mid.x, mid.y, width, 36. * scale, angle);
    }

    pub(super) fn cel(&mut self, pose: PinchPose, x: f32, y: f32, w: f32, h: f32, rot: f32) {
        let (k, i) = (pose.kind, pose.frame);
        let scale = w / cel_dims(k).x;
        let time = self.clock.unwrap_or(0.);
        let follow = if self.motion.key.is_none() {
            1.
        } else {
            1. - (-26. * (time - self.motion.last_time).max(0.)).exp()
        };
        let eye = [11., 11., 11., 11., 8., 6., 8., 8., 7., 20.][k];
        let size = body_scale(k, i);
        self.motion.factor += (scale * size - self.motion.factor) * follow;
        self.motion.eye_line += (eye * scale - self.motion.eye_line) * follow;
        self.motion.gaze = self.motion.gaze.lerp(self.mood.gaze, follow * 0.55);
        self.motion.cover += (self.mood.cover - self.motion.cover) * follow * 0.48;
        self.motion.angle += (rot - self.motion.angle) * follow;
        let u = self
            .motion
            .advance(pose, time, vec2(x, y - eye * scale), scale);
        let m = *self.motion;
        let rot = m.angle;
        let factor = m.factor;
        let face = m.at;
        let at = face + Vec2::Y * m.eye_line;
        let (old, frame) = m.previous;

        // Never cut to a full drawing for a single frame on the way
        // through a stroke. Reserve those drawings for sustained acting
        // (e.g. binoculars and folded hands) and the final cheers.
        let detail = |kind, frame| {
            matches!(
                (kind, frame),
                (3, 9..=11) | (5, 7..=9 | 11) | (6, 7..=11) | (9, 6..=11)
            )
        };
        let from = m.previous_ink;
        let to = detail(k, i);
        let still = self.clock.is_none();
        // Keep the binoculars, cheek rest and brush in contact through
        // consecutive drawings, even if the previous settle was interrupted.
        let close = m.travel < 16. && old == k && detail(old, frame);
        let mix = ease((u - 0.23) / 0.54);
        let full = |c: &mut Self, a: usize, b: usize, alpha: f32| {
            let ratio = factor / body_scale(a, b);
            let dims = if a == k {
                vec2(w, h) / scale
            } else {
                cel_dims(a)
            };
            let mut cel = Sprite::from_image(c.art.pinch[a].cloud[b].clone());
            cel.color = color(WHITE, alpha);
            c.put(
                cel,
                face.x,
                face.y - 51. * factor - c.art.crest[a][b] * ratio,
                dims.x * ratio,
                dims.y * ratio,
                rot,
            );
        };
        if still || (to && u >= 1.) {
            self.motion.ink = 1.;
            full(self, k, i, 1.);
            return;
        }
        if close && from >= 0.99 && to {
            self.motion.ink = 1.;
            if mix < 1. {
                full(self, old, frame, 1. - mix * mix);
            }
            if mix > 0. {
                full(self, k, i, mix * (2. - mix));
            }
            return;
        }
        let linked = close && to;
        let out = if linked {
            0.
        } else {
            from * (1. - ease(u / 0.26))
        };
        let settle = if linked {
            from + (1. - from) * ease(u / 0.45)
        } else if to {
            ease((u - 0.73) / 0.27)
        } else {
            0.
        };
        let ink = out + settle;
        self.motion.ink = settle;
        let start = self.items.len();
        let (a, b) = if u < 0.5 { (old, frame) } else { (k, i) };
        // The highlight and pupils stay on one layer. A slight squash on
        // the passing pose cushions expression changes without double eyes.
        let flex = 0.024 * (m.travel / 65.).min(1.) * (4. * u * (1. - u));
        let mood = self.mood;
        let flex = flex + 0.04 * mood.dip - 0.026 * mood.excitement;
        let expression = if mood.yawn > 0.55 {
            &self.art.faces[9][8]
        } else if mood.excitement > 0.7 && pose.landing.is_none() {
            &self.art.faces[4][11]
        } else if mood.worry > 0.66 && pose.holding {
            &self.art.faces[9][2]
        } else {
            &self.art.faces[a][b]
        };
        self.look(
            expression.clone(),
            face,
            vec2(140. * (1. + flex), 108. * (1. - flex)) * factor,
            rot,
            m.gaze,
        );
        if pose.holding {
            for side in [-1., 1.] {
                let mut blush = Sprite::from_image(self.art.puff.clone());
                blush.color = color(0xff8aaf, mood.cheeks * 0.68);
                self.put(
                    blush,
                    face.x + side * 31.,
                    face.y + 11.,
                    14. + 10. * mood.cheeks,
                    8. + 9. * mood.cheeks,
                    0.,
                );
            }
            if mood.yawn > 0.08 {
                let mut mouth = Sprite::from_image(self.art.puff.clone());
                mouth.color = color(0x5e2855, mood.yawn);
                self.put(
                    mouth,
                    face.x,
                    face.y + 11.,
                    16. * mood.yawn,
                    19. * mood.yawn,
                    0.,
                );
            }
        }
        // Bring the upcoming fruit into the closing hands after the reaction.
        if pose.holding && k >= 3 {
            let grow = if m.previous_hold && old == k {
                1.
            } else {
                ease(u / 0.94)
            };
            let spin = [0., 0., 0., 0., 0., -0.45, 0.55, -0.65, 0.3, 0.12][k];
            self.fruit(
                k,
                at.x,
                HOLD_Y[k] + 14. * (1. - grow) + mood.dip * 7. + mood.fidget * 5.,
                HAND_SIZE[k] * grow,
                spin + mood.fidget * 0.15,
                mood.squeeze * 0.04,
                Actor::Hud(11),
                false,
                false,
            );
        }
        // Both sleeves go behind both palms during claps and crossed poses.
        let hands = [-1., 1.].map(|side| {
            let j = usize::from(side > 0.);
            let shoulder = face + vec2(side * 45., 17.) * factor;
            let mut palm = at + m.drawn[j];
            if pose.holding && k >= 3 {
                palm += vec2(-side * mood.squeeze * 3., mood.dip * 7. + mood.fidget * 5.);
            }
            let peek = if side > 0. { m.cover.powi(2) } else { m.cover };
            palm = palm.lerp(face + vec2(side * 20., 3.), peek);

            // The offset is the centre of the cuff in the painted glove.
            // Mirror both around the same axis, including right-hand sources.
            let project = |key| {
                let (index, mut joint) = match key {
                    _ if peek > 0.35 => (7, vec2(-6., 15.)),
                    (1, 9) if j == 1 => (16, vec2(9., 13.)),
                    (1, 10) if j == 1 => (17, vec2(-15., 5.)),
                    (1, 11) => (18, vec2(3., 14.)),
                    (0..=2, 0..=5) if j == 1 => (10, vec2(-5., -16.)),
                    (0..=2, 5) => (13, vec2(-12., -11.)),
                    (6, 1) => (11, vec2(5., 16.)),
                    (8 | 9, 0) => (12, vec2(-11., -8.)),
                    (8, 7 | 11) if j == 0 => (8, vec2(-12., 11.)),
                    (8, 8..=10) if j == 1 => (8, vec2(-12., 11.)),
                    (8, 11) if j == 1 => (9, vec2(11., -3.)),
                    (0, 9 | 10) | (6, 7..=11) => (7, vec2(-6., 15.)),
                    (3..=9, 0) | (3 | 4, 1) => (6, vec2(-12., -6.)),
                    (0..=2, 0..=4) if j == 0 => (5, vec2(-17., -2.)),
                    (2, 10) if j == 1 => (3, vec2(5., 13.)),
                    (2, 11) | (7, 7..=11) if j == 0 => (3, vec2(5., 13.)),
                    (6..=8, 6) | (5, 10..=11) if j == 0 || key.0 != 5 => (15, vec2(-5., -10.)),
                    (2, 9..=11) | (7, 7..=11) => (14, vec2(-3., -13.)),
                    (4, 2..=5) => (4, vec2(6., 14.)),
                    (0 | 4, 11) | (6..=8, 5) => (2, vec2(9., 13.)),
                    (0..=2, 7) | (3, 2..=7) | (5, 1 | 3) | (7 | 8 | 9, 1) => (0, vec2(10., -11.)),
                    _ => (1, vec2(9., -11.)),
                };
                if !matches!(index, 16 | 17) {
                    joint.x *= -side;
                }
                let angle = m.turn[j];
                let cuff = Vec2::from_angle(-angle).rotate(joint) * (factor * 0.83);
                (index, angle, cuff)
            };
            let before = project((old, frame));
            let after = project((k, i));
            let wrist = palm + before.2.lerp(after.2, mix);
            self.sleeve(shoulder, wrist, side, factor, 1.);
            (palm, before, after, side)
        });
        for (palm, before, after, side) in hands {
            // Draw only one set of fingers; tuck briefly as the palm turns.
            let (index, angle, _) = if mix < 0.5 { before } else { after };
            let mut glove = Sprite::from_image(self.art.painted[index].clone());
            glove.flip_x = (side > 0.) != matches!(index, 9 | 10 | 14 | 16 | 17);
            let tuck = if before.0 == after.0 {
                0.
            } else {
                0.11 * 4. * mix * (1. - mix)
            };
            let width = 48. * factor * (1. - tuck);
            let mut shadow = glove.clone();
            shadow.color = color(0x31184c, 0.26);
            self.put(
                shadow,
                palm.x + factor,
                palm.y + 2. * factor,
                width,
                48. * factor,
                angle,
            );
            self.put(glove, palm.x, palm.y, width, 48. * factor, angle);
        }
        if ink > 0. {
            for (sprite, _) in &mut self.items[start..] {
                sprite
                    .color
                    .set_alpha(sprite.color.alpha() * (1. - ink * ink));
            }
            full(self, a, b, ink * (2. - ink));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_drop_has_intermediate_poses_and_settles() {
        for k in 0..10 {
            let mut track = Track::default();
            let mut game = Game::default();
            game.start();
            game.now = k;
            game.next = (k + 1) % 10;
            let mut intermediate = 0;
            for tick in 0..360 {
                if tick == 12 {
                    game.drop_ball();
                }
                let now = tick as f32 / 120.;
                let pose = PinchPose::current(&game, now).unwrap();
                let u = track.advance(pose, now, Vec2::ZERO, 1.);
                if u > 0. && u < 1. && track.travel >= 20. {
                    intermediate += 1;
                }
                assert!(
                    track
                        .palms
                        .iter()
                        .all(|p| p.is_finite() && p.length() < 140.)
                );
                game.step(1. / 120.);
            }
            assert!(intermediate > 10, "fruit {k}");
            let (_, _, holding) = track.key.unwrap();
            assert!(holding);
            assert!(track.palms[0].distance(gloves(game.now, 0)[0]) < 0.01);
        }
    }

    #[test]
    fn interruption_continues_from_rendered_wrists() {
        let mut track = Track::default();
        let mut pose = PinchPose {
            kind: 4,
            frame: 0,
            holding: true,
            landing: None,
        };
        track.advance(pose, 0., Vec2::ZERO, 1.);
        pose.holding = false;
        pose.frame = 2;
        track.advance(pose, 0.1, Vec2::ZERO, 1.);
        track.advance(pose, 0.2, Vec2::ZERO, 1.);
        let midway = track.palms;
        pose.kind = 8;
        pose.frame = 1;
        track.advance(pose, 0.21, Vec2::ZERO, 1.);
        assert_eq!(midway, track.palms);
    }
}

#[cfg(test)]
#[test]
fn aiming_tracks_input_even_mid_gesture() {
    for hz in [30., 60., 120.] {
        let mut track = Track::default();
        let mut pose = PinchPose {
            kind: 4,
            frame: 0,
            holding: true,
            landing: None,
        };
        for n in 0..30 {
            if n == 2 {
                pose.holding = false;
                pose.frame = 2;
            }
            track.anchor = 260. + n as f32 * 4.;
            track.advance(pose, n as f32 / hz, vec2(track.anchor, 130.), 1.);
            assert!((track.at.x - track.anchor).abs() < 0.001);
            assert!((track.at.y - 130.).abs() < 0.001);
        }
    }
}

#[cfg(test)]
#[test]
fn wide_gestures_get_multiple_intermediate_frames() {
    for (k, i) in [
        (0, 9),
        (0, 11),
        (1, 10),
        (2, 10),
        (3, 9),
        (4, 6),
        (5, 7),
        (6, 7),
        (7, 10),
        (8, 8),
        (9, 6),
    ] {
        let mut track = Track::default();
        let mut pose = PinchPose {
            kind: k,
            frame: i - 1,
            holding: false,
            landing: None,
        };
        track.advance(pose, 0., Vec2::ZERO, 1.);
        pose.frame = i;
        if k != 4 {
            pose.landing = Some((0., Vec2::ZERO));
        }
        let mut count = 0;
        for tick in 0..20 {
            let before = track.palms;
            let u = track.advance(pose, 1. + tick as f32 / 60., Vec2::ZERO, 1.);
            if u > 0. && u < 1. {
                count += 1;
            }
            for j in 0..2 {
                assert!(before[j].distance(track.palms[j]) < 19., "{k} pose {i}");
            }
        }
        assert!(count >= 6, "{k} pose {i} had {count} in-betweens");
    }
}
#[cfg(test)]
#[test]
fn mitten_handoff_starts_at_last_pose_and_finishes_at_full_scale() {
    let mut track = Track::default();
    let pose = PinchPose {
        kind: 9,
        frame: 11,
        holding: false,
        landing: None,
    };
    track.anchor = 380.;
    track.advance(pose, 1., vec2(380., 143.), 1.);
    let (start, at, hands) = track.catch(1.);
    assert_eq!(start, 0.);
    assert_eq!(at, vec2(0., 143.));
    assert_eq!(hands, track.palms);
    assert!((track.catch(1.12).0 - 0.5).abs() < 0.001);
    assert_eq!(track.catch(1.25).0, 1.);
}

#[cfg(test)]
#[test]
fn painted_hands_carry_motion_between_keys_at_display_rate() {
    for hz in [30., 60., 120.] {
        for k in 0..10 {
            let mut game = Game::default();
            game.start();
            game.now = k;
            game.next = (k + 1) % 10;
            let mut track = Track::default();
            let mut carried = false;
            for tick in 0..(hz as usize * 4) {
                if tick == 6 {
                    game.drop_ball();
                }
                let now = tick as f32 / hz;
                let pose = PinchPose::current(&game, now).unwrap();
                let previous = track.drawn;
                let key = track.key;
                track.eye_line = [11., 11., 11., 11., 8., 6., 8., 8., 7., 20.][pose.kind];
                track.advance(pose, now, vec2(360., 130.), 1.);
                for (p, q) in previous.into_iter().zip(track.drawn) {
                    assert!(q.is_finite());
                    if tick > 0 {
                        let distance = p.distance(q);
                        assert!(
                            distance * hz < 1100.,
                            "{k} at {hz} Hz, tick {tick}: {distance}"
                        );
                        carried |= key != track.key && distance > 0.02;
                    }
                }
                for _ in 0..(120. / hz) as usize {
                    game.step(1. / 120.);
                }
            }
            assert!(carried, "{k} at {hz} Hz");
        }
    }
}

#[cfg(test)]
#[test]
fn missed_refresh_does_not_skip_the_star_lift() {
    let mut track = Track::default();
    let mut pose = PinchPose {
        kind: 4,
        frame: 0,
        holding: true,
        landing: None,
    };
    track.advance(pose, 0., Vec2::ZERO, 1.);
    pose.holding = false;
    pose.frame = 2;
    let mut time = 0.;
    for ms in [
        16, 17, 32, 17, 52, 16, 17, 41, 17, 16, 33, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17,
    ] {
        let before = track.drawn;
        time += ms as f32 / 1000.;
        track.advance(pose, time, Vec2::ZERO, 1.);
        for (p, q) in before.into_iter().zip(track.drawn) {
            assert!(p.distance(q) <= 15.001);
        }
    }
    for (p, q) in track.drawn.into_iter().zip(gloves(4, 2)) {
        assert!(p.distance(q) < 0.5);
    }
}
