// Coordinates are in the local crop of each roster drawing. Round lobes follow
// the edible body, leaving fine stems, crowns and hair free to overlap.
use super::*;
const BODY: [&[(i16, i16, i16)]; 11] = [
    &[
        (68, 116, 55),
        (68, 72, 43),
        (68, 94, 50),
        (45, 128, 41),
        (91, 128, 41),
    ],
    &[(92, 97, 69)],
    &[
        (68, 102, 64),
        (68, 92, 61),
        (68, 79, 55),
        (68, 52, 32),
        (68, 32, 18),
        (68, 16, 9),
    ],
    &[(70, 104, 67), (70, 92, 60)],
    &[
        (84, 85, 48),
        (84, 47, 24),
        (84, 24, 13),
        (84, 13, 8),
        (42, 76, 25),
        (22, 68, 13),
        (12, 64, 8),
        (126, 76, 25),
        (146, 68, 13),
        (156, 64, 8),
        (54, 122, 24),
        (43, 141, 14),
        (39, 149, 8),
        (114, 122, 24),
        (125, 141, 14),
        (129, 149, 8),
    ],
    &[
        (72, 100, 65),
        (58, 104, 54),
        (86, 104, 54),
        (72, 72, 43),
        (42, 62, 25),
        (102, 62, 25),
    ],
    &[
        (74, 119, 64),
        (74, 95, 55),
        (74, 69, 29),
        (74, 47, 17),
        (37, 91, 21),
        (111, 91, 21),
    ],
    &[(76, 94, 57), (61, 113, 48), (49, 123, 38), (78, 80, 55)],
    &[(61, 109, 58), (65, 88, 50), (76, 58, 36), (82, 47, 31)],
    &[(60, 110, 56), (79, 92, 61), (99, 72, 55), (111, 57, 42)],
    &[(86, 105, 77), (80, 105, 76), (92, 105, 76)],
];
// Body centre and reference radius in the same coordinates as BODY.
const REG: [(f32, f32, f32); 11] = [
    (68., 103., 65.),
    (92., 97., 69.),
    (68., 98., 64.),
    (70., 104., 67.),
    (84., 85., 77.),
    (72., 100., 68.),
    (74., 114., 65.),
    (72., 95., 61.),
    (61., 106., 58.),
    (79., 92., 68.),
    (86., 105., 82.),
];
pub fn art_scale(k: usize) -> f32 {
    R[k] / REG[k].2
}
pub fn art_offset(k: usize) -> Vec2 {
    let (x, y, _) = REG[k];
    vec2(x, y)
}

#[derive(Clone, Copy, Default)]
struct Disc {
    at: Vec2,
    r: f32,
}
#[derive(Clone, Copy, Default)]
pub struct Shape {
    parts: [Disc; 16],
    count: usize,
    pub min: Vec2,
    pub max: Vec2,
}
impl Shape {
    pub fn new(k: usize, angle: f32) -> Self {
        let mut shape = Self::default();
        let axis = Vec2::from_angle(angle) * art_scale(k);
        for &(x, y, r) in BODY[k] {
            let at = axis.rotate(vec2(x as f32, y as f32) - art_offset(k));
            let r = r as f32 * art_scale(k);
            shape.min = shape.min.min(at - Vec2::splat(r));
            shape.max = shape.max.max(at + Vec2::splat(r));
            shape.parts[shape.count] = Disc { at, r };
            shape.count += 1;
        }
        shape
    }
    fn parts(&self) -> &[Disc] {
        &self.parts[..self.count]
    }
    // The deepest contact supplies one impulse, even at overlapping lobes.
    pub fn contact(&self, other: &Self, delta: Vec2) -> Option<(Vec2, f32)> {
        if (delta + self.min).cmpgt(other.max).any() || (delta + self.max).cmplt(other.min).any() {
            return None;
        }
        let mut hit = None;
        let mut depth = -1.;
        for a in self.parts() {
            for b in other.parts() {
                let d = delta + a.at - b.at;
                let r = a.r + b.r;
                if d.length_squared() <= r * r {
                    let overlap = r - d.length();
                    if overlap > depth {
                        depth = overlap;
                        hit = Some((d.try_normalize().unwrap_or(Vec2::NEG_Y), depth));
                    }
                }
            }
        }
        hit
    }
    pub fn landing(&self, x: f32, balls: &[Ball]) -> f32 {
        let mut y = 642. - self.max.y;
        for b in balls {
            let other = Self::new(b.k, b.angle());
            for a in self.parts() {
                for d in other.parts() {
                    let dx = x + a.at.x - b.p.x - d.at.x;
                    let h = (a.r + d.r).powi(2) - dx * dx;
                    if h >= 0. {
                        y = y.min(b.p.y + d.at.y - a.at.y - h.sqrt());
                    }
                }
            }
        }
        y + self.max.y
    }
}

pub fn outline_distance(k: usize, p: Vec2) -> f32 {
    BODY[k]
        .iter()
        .map(|&(x, y, r)| p.distance(vec2(x as f32, y as f32)) - r as f32)
        .fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_fruits_settle_on_their_lower_edge_and_stay_inside() {
        for k in 0..11 {
            for side in [-1., 1.] {
                let mut g = Game::default();
                g.start();
                g.now = k;
                g.x = 360. + side * 300.;
                g.drop_ball();
                for _ in 0..360 {
                    g.step(1. / 120.);
                    let b = g.balls[0];
                    let shape = Shape::new(k, b.angle());
                    assert!(
                        b.p.x + shape.min.x >= 193. - 0.001 && b.p.x + shape.max.x <= 527. + 0.001
                    );
                    assert!(b.p.y + shape.max.y <= 642.001);
                }
                let b = g.balls[0];
                assert!(
                    (b.p.y + Shape::new(k, b.angle()).max.y - 642.).abs() < 0.15,
                    "{k}"
                );
            }
        }
    }
    #[test]
    fn guide_matches_first_contact_for_every_pair() {
        for lower in 0..11 {
            let mut g = Game::default();
            g.spawn(lower, 360., 480.);
            g.balls[0].spin = 0.42;
            let bottom = Shape::new(lower, 0.42);
            for upper in 0..11 {
                let top = Shape::new(upper, 0.);
                let y = top.landing(367., &g.balls) - top.max.y;
                let delta = vec2(7., y - 480.);
                assert!(top.contact(&bottom, delta - Vec2::Y * 0.02).is_none());
                assert!(top.contact(&bottom, delta + Vec2::Y * 0.02).is_some());
            }
        }
    }
    #[test]
    fn star_valleys_are_open_and_points_rotate() {
        let star = Shape::new(4, 0.);
        let apple = Shape::new(0, 0.);
        assert!(apple.contact(&star, vec2(0., -39.)).is_some());
        assert!(apple.contact(&star, vec2(0., 39.)).is_none());
        let turned = Shape::new(4, std::f32::consts::PI);
        assert!(apple.contact(&turned, vec2(0., 39.)).is_some());
    }
}
