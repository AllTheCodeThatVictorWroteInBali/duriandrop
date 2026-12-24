use super::*;
pub const NAMES: [&str; 11] = [
    "Water Apple",
    "Lychee",
    "Snake Fruit",
    "Passion Fruit",
    "Starfruit",
    "Mangosteen",
    "Dragon Fruit",
    "Mango",
    "Papaya",
    "Jackfruit",
    "Durian",
];
pub const R: [f32; 11] = [13., 17., 20., 24., 28., 33., 38., 44., 51., 62., 84.];
pub const WHEEL: [(i32, i32); 10] = [
    (654, 123),
    (671, 142),
    (677, 172),
    (669, 204),
    (646, 227),
    (612, 237),
    (580, 230),
    (558, 206),
    (548, 176),
    (556, 139),
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Title,
    Mode,
    Help,
    Roster,
    Board,
    Options,
    Play,
    Pause,
    End,
}
use Page::*;
pub const TECHNIQUE: [&str; 11] = [
    "FINGERTIP DROP",
    "STEM PINCH",
    "PALM SLIDE",
    "CRADLE DROP",
    "UPWARD TOSS",
    "ROLL & BRUSH",
    "PALM PUSH",
    "SMOOTH SLIP",
    "WEIGHTED DROP",
    "HEAVY LIFT",
    "OVEN MITTS",
];
pub const HOLD_Y: [f32; 11] = [
    199., 202., 199., 202., 192., 197., 200., 193., 191., 189., 188.,
];
pub const DURATION: [f32; 11] = [
    0.38, 0.42, 0.45, 0.38, 1.28, 0.48, 0.44, 0.50, 0.55, 0.61, 0.67,
];
pub const PRACTICE: usize = 5;
#[derive(Clone, Copy)]
pub struct Ball {
    pub p: Vec2,
    pub v: Vec2,
    pub k: usize,
    pub age: f32,
    pub bounce: f32,
    pub dropped: bool,
    pub spin: f32,
    pub turn: f32,
    pub omega: f32,
    pub id: u32,
}
impl Ball {
    pub fn angle(&self) -> f32 {
        self.spin + self.turn
    }
    pub fn terrified(&self) -> bool {
        // Only Starfruit has a high upward toss. Its smile changes at the apex.
        self.dropped && (self.k != 4 || self.v.y >= 0.)
    }
}
const FRICTION: f32 = 0.35;
const SPIN_INERTIA: f32 = 0.4;

fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

// `arm` runs from the centre of `b` to the contact point.
fn contact_velocity(b: &Ball, arm: Vec2) -> Vec2 {
    b.v + b.omega * vec2(-arm.y, arm.x)
}

fn spin_response(arm: Vec2, t: Vec2, r: f32) -> f32 {
    cross(arm, t).powi(2) / (SPIN_INERTIA * r * r)
}

fn push_spin(b: &mut Ball, arm: Vec2, t: Vec2, j: f32) {
    b.v += t * j;
    b.omega += cross(arm, t * j) / (SPIN_INERTIA * R[b.k].powi(2));
}

// Hard hits flick the ball toward its sideways drift, or by id when it drops straight.
fn kick(b: &mut Ball, speed: f32) {
    let dir = if b.v.x.abs() > 1. {
        b.v.x.signum()
    } else if b.id % 2 == 0 {
        1.
    } else {
        -1.
    };
    b.omega += dir * (speed / 900.).min(1.) * 5.5;
}

pub struct Impact {
    pub p: Vec2,
    pub age: f32,
    pub k: usize,
}
pub struct Burst {
    pub k: usize,
    pub rescue: bool,
    pub p: Vec2,
    pub age: f32,
    pub points: u32,
    pub combo: u32,
}
// Keep the effects on their authored timeline while giving fast hand
// movements enough screen time to follow through. Input cooldowns are separate.
pub const REACTION_RATE: [f32; 10] = [0.68, 0.86, 0.82, 0.90, 0.92, 0.80, 0.89, 0.76, 0.82, 1.0];
// End times of the landing poses, relative to first contact.
pub const LANDING_TIMES: [&[f32]; 10] = [
    &[0.073, 0.166, 0.263, 0.49],                      // Water Apple clap
    &[0.073, 0.25, 0.49, 0.76],                        // Lychee kiss
    &[0.085, 0.225, 0.415, 0.72],                      // Snake Fruit fist pump
    &[0.095, 0.245, 0.47, 0.79],                       // Passion Fruit binoculars
    &[0.12, 0.61],                                     // Starfruit impact and cheer
    &[0.085, 0.215, 0.325, 0.44, 0.565, 0.73, 0.98],   // Mangosteen brush
    &[0.10, 0.23, 0.355, 0.50, 0.70, 0.94, 1.26],      // Dragon Fruit night night
    &[0.095, 0.215, 0.345, 0.455, 0.60, 0.78, 1.065],  // Mango fist pumps
    &[0.095, 0.225, 0.365, 0.515, 0.655, 0.875, 1.18], // Papaya brow wipe
    &[0.11, 0.29, 0.48, 0.70, 0.89, 1.12, 1.43],       // Jackfruit exhaustion
];
#[derive(Clone, Copy)]
pub struct PinchDrop {
    pub kind: usize,
    pub id: u32,
    pub age: f32,
    pub contact: Option<(f32, Vec2)>,
}
#[derive(Resource)]
pub struct Game {
    pub page: Page,
    pub sel: usize,
    pub back: Page,
    pub mode: usize,
    pub tab: usize,
    pub balls: Vec<Ball>,
    pub fx: Vec<Burst>,
    pub impacts: Vec<Impact>,
    pub windup: f32,
    pub idle: f32,

    pub release_age: f32,
    pub score: u32,
    pub top: usize,
    pub count: u32,
    pub time: f32,
    pub danger: f32,
    pub wait: f32,
    pub pinch: Option<PinchDrop>,
    pub released: (f32, usize),
    pub x: f32,
    pub now: usize,
    pub next: usize,
    pub sound: bool,
    pub motion: bool,
    pub guide: bool,
    pub note: f32,
    pub seed: u64,
    pub serial: u32,
    pub combo: u32,
    pub chain: f32,
    pub records: Vec<(u64, u32, usize)>,
    pub record: bool,
    pub mouse: Vec2,
    pub won: bool,
}
#[cfg(target_arch = "wasm32")]
fn day() -> u64 {
    (js_sys::Date::now() / 86_400_000.) as u64
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
#[cfg(target_arch = "wasm32")]
fn stored(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

#[cfg(not(target_arch = "wasm32"))]
fn day() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400
}
#[cfg(not(target_arch = "wasm32"))]
fn path() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Application Support/Durian Drop/scores.txt")
}
impl Default for Game {
    fn default() -> Self {
        let mut g = Self {
            page: Title,
            sel: 0,
            back: Title,
            mode: 0,
            tab: 0,
            balls: vec![],
            fx: vec![],
            impacts: vec![],
            windup: 0.,
            idle: 0.,
            release_age: 10.,
            score: 0,
            top: 0,
            count: 0,
            time: 0.,
            danger: 0.,
            wait: 0.,
            pinch: None,
            released: (360., 0),
            x: 360.,
            now: 0,
            next: 1,
            sound: true,
            motion: true,
            guide: true,
            note: 0.,
            seed: day(),
            serial: 0,
            combo: 0,
            chain: 0.,
            records: vec![],
            record: false,
            mouse: Vec2::ZERO,
            won: false,
        };
        g.read();
        #[cfg(target_arch = "wasm32")]
        if let Some(data) = stored("durian.settings") {
            g.restore_settings(&data);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !cfg!(test) && std::env::var_os("DURIAN_REVIEW").is_none() {
            g.load_preferences(&path().with_file_name("settings.txt"));
        }
        g
    }
}
impl Game {
    fn restore_settings(&mut self, data: &str) {
        if let [sound, motion, guide] = data.trim().as_bytes()
            && [sound, motion, guide]
                .iter()
                .all(|&&c| matches!(c, b'0' | b'1'))
        {
            self.sound = *sound == b'1';
            self.motion = *motion == b'1';
            self.guide = *guide == b'1';
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn load_preferences(&mut self, file: &std::path::Path) {
        if let Ok(data) = std::fs::read_to_string(file) {
            self.restore_settings(&data);
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub fn save_settings(&self) {
        if let Some(store) = storage() {
            let _ = store.set_item("durian.settings", &self.settings_string());
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_settings(&self) {
        if let Err(err) = self.write_preferences(&path().with_file_name("settings.txt")) {
            warn!("Unable to save preferences: {err}");
        }
    }
    fn settings_string(&self) -> String {
        format!(
            "{}{}{}",
            self.sound as u8, self.motion as u8, self.guide as u8
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn write_preferences(&self, file: &std::path::Path) -> std::io::Result<()> {
        let data = self.settings_string();
        std::fs::create_dir_all(file.parent().unwrap())?;
        std::fs::write(file, data)
    }
    pub fn read(&mut self) {
        #[cfg(target_arch = "wasm32")]
        let Some(data) = stored("durian.scores") else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        let data = std::fs::read_to_string(path()).unwrap_or_default();
        self.records = data
            .lines()
            .filter_map(|l| {
                let mut s = l.split_whitespace();
                Some((
                    s.next()?.parse().ok()?,
                    s.next()?.parse().ok()?,
                    s.next()?.parse::<usize>().ok()?.min(10),
                ))
            })
            .collect()
    }
    pub fn best(&self, tab: usize) -> (u32, usize) {
        let n = day();
        self.records
            .iter()
            .filter(|(d, _, _)| match tab {
                0 => *d == n,
                1 => *d <= n && n - *d < 7,
                _ => true,
            })
            .map(|&(_, s, k)| (s, k))
            .max()
            .unwrap_or_default()
    }
    pub fn go(&mut self, p: Page) {
        self.page = p;
        self.sel = 0;
        self.note = 480.
    }
    pub fn width(&self) -> f32 {
        if self.mode == 2 { 195. } else { 167. }
    }
    pub fn clamp_aim(&mut self) {
        let shape = Shape::new(self.now, 0.);
        self.x = self.x.clamp(
            360. - self.width() - shape.min.x,
            360. + self.width() - shape.max.x,
        );
    }
    fn random(&mut self) -> usize {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let roll = self.seed >> 32;
        if self.mode != 3 && self.top >= 5 && roll % 6 == 0 {
            5 + ((roll / 6) as usize % (self.top - 4))
        } else {
            (roll % 5) as usize
        }
    }
    pub fn start(&mut self) {
        self.go(Play);
        self.balls.clear();
        self.fx.clear();
        self.impacts.clear();
        self.windup = 0.;
        self.idle = 0.;
        self.release_age = 10.;
        self.x = 360.;
        self.time = 0.;
        self.wait = 0.;
        self.pinch = None;
        self.score = 0;
        self.top = 0;
        self.count = 0;
        self.chain = 0.;
        self.combo = 0;
        self.danger = 0.;
        self.won = false;
        if self.mode == 3 {
            self.seed = day();
            for i in 0..5 {
                let k = self.random() + 2;
                self.spawn(k, 228. + i as f32 * 66., 590.)
            }
        }
        self.now = self.random();
        self.next = self.random();
        if self.mode == PRACTICE {
            self.now = 4;
            self.next = 5;
        }
    }
    pub fn spawn(&mut self, k: usize, x: f32, y: f32) {
        self.serial += 1;
        self.balls.push(Ball {
            p: vec2(x, y),
            v: Vec2::ZERO,
            k,
            age: 0.,
            bounce: 0.,
            dropped: false,
            spin: 0.,
            turn: 0.,
            omega: 0.,
            id: self.serial,
        })
    }
    pub fn request_drop(&mut self) {
        if self.wait > 0. || self.windup > 0. {
            return;
        }
        if self.motion && self.pinch.is_none() {
            self.windup = 0.083;
        } else {
            self.drop_ball();
        }
    }
    pub fn drop_ball(&mut self) {
        if self.wait > 0. {
            return;
        }
        self.clamp_aim();
        self.released = (self.x, self.now);
        self.windup = 0.;
        self.idle = 0.;
        self.release_age = 0.;
        let k = self.now;
        if self.mode == PRACTICE {
            self.balls.clear();
        }
        self.spawn(k, self.x, HOLD_Y[k]);
        let b = self.balls.last_mut().unwrap();
        b.dropped = true;
        self.pinch = (k < LANDING_TIMES.len()).then_some(PinchDrop {
            kind: k,
            id: b.id,
            age: 0.,
            contact: None,
        });
        b.v.y = [15., 0., 36., 118., -605., -42., 177., 29., 152., 197., 71.][k];
        b.spin = [0., 0., 0., 0., 0., -0.26, 0.45, 0.35, 0.55, 0.12, 0.][k];
        self.now = self.next;
        self.next = if self.mode == PRACTICE {
            (self.now + 1) % 11
        } else {
            self.random()
        };
        self.wait = DURATION[k];
        self.note = if k == 4 { 784. } else { 350. - k as f32 * 13. }
    }
    fn finish(&mut self) {
        self.go(End);
        self.note = 196.;
        self.record = self.score > self.best(2).0;
        self.records.push((day(), self.score, self.top));
        #[cfg(target_arch = "wasm32")]
        if let Some(store) = storage() {
            let data = self
                .records
                .iter()
                .map(|(d, s, k)| format!("{d} {s} {k}"))
                .collect::<Vec<_>>()
                .join("\n");
            let _ = store.set_item("durian.scores", &data);
        }
        #[cfg(all(not(test), not(target_arch = "wasm32")))]
        {
            let p = path();
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(p)
            {
                let _ = writeln!(f, "{} {} {}", day(), self.score, self.top);
            }
        }
    }
    pub fn step(&mut self, h: f32) {
        if self.page != Play {
            return;
        }
        self.wait -= h;
        self.idle += h;
        self.release_age += h;
        if self.windup > 0. {
            self.windup = (self.windup - h).max(0.);
            if self.windup == 0. {
                self.drop_ball();
            }
        }
        // The countdown, cooldowns and HUD keep real time during hit-stop.
        self.chain -= h;
        self.time += h;
        for f in &mut self.fx {
            f.age += h;
        }
        self.fx.retain(|f| f.age < 1.65);
        for impact in &mut self.impacts {
            impact.age += h;
        }
        self.impacts.retain(|f| f.age < 0.72);

        let slow = self
            .fx
            .iter()
            .filter(|f| f.k >= 7)
            .fold(1.0_f32, |rate, f| {
                rate.min(if f.age < 0.038 {
                    0.
                } else if f.k == 10 && f.age < 0.54 {
                    0.32 + 0.68 * (f.age / 0.54).powi(2)
                } else {
                    1.
                })
            });
        let h = if self.motion { h * slow } else { h };
        if h == 0. {
            if self.mode == 1 && self.time >= 60. {
                self.finish();
            }
            return;
        }
        let danger_before = self.danger;
        let count_before = self.count;
        if let Some(drop) = &mut self.pinch {
            drop.age += h;
            if drop.contact.is_some_and(|(at, _)| {
                (drop.age - at) * REACTION_RATE[drop.kind]
                    >= *LANDING_TIMES[drop.kind].last().unwrap()
            }) {
                self.pinch = None;
            }
        }
        let width = self.width();
        for b in &mut self.balls {
            b.age += h;
            b.bounce = (b.bounce - h).max(0.);
            b.v.y += 1210. * h;
            b.p += b.v * h;
            if b.dropped && b.k == 9 && b.age < 0.55 {
                // Let the heavy rind roll toward its side during descent.
                b.spin = 0.12 + 0.45 * (b.age * std::f32::consts::PI / 0.55).sin().powi(2);
            } else {
                b.spin = (b.spin + b.v.x * h / R[b.k] * 0.5).clamp(-0.6, 0.6) * (1. - h * 1.6);
            }
            b.turn += b.omega * h;
            b.omega = (b.omega * (1. - h * 0.8)).clamp(-14., 14.);
        }
        let mut shapes: Vec<_> = self.balls.iter().map(|b| Shape::new(b.k, b.angle())).collect();
        for _ in 0..7 {
            let mut merge = None;
            'pairs: for i in 0..self.balls.len() {
                let (prev, rest) = self.balls.split_at_mut(i);
                let a = &mut rest[0];
                let r = R[a.k];
                let shape = &shapes[i];
                let left = 360. - width - shape.min.x;
                let right = 360. + width - shape.max.x;
                if a.p.x < left || a.p.x > right {
                    if (a.p.x < left && a.v.x < 0.) || (a.p.x > right && a.v.x > 0.) {
                        a.v.x *= -0.32;
                    }
                    a.p.x = a.p.x.clamp(left, right);
                }
                if a.p.y > 642. - shape.max.y {
                    a.p.y = 642. - shape.max.y;
                    if let Some(drop) = &mut self.pinch
                        && drop.id == a.id
                        && drop.contact.is_none()
                    {
                        drop.contact = Some((drop.age, a.p));
                    }
                    if a.dropped {
                        self.impacts.push(Impact {
                            p: a.p + Vec2::Y * shape.max.y,
                            age: 0.,
                            k: a.k,
                        });
                    }
                    a.dropped = false;
                    let fall = a.v.y.max(0.);
                    if a.v.y > 130. {
                        a.bounce = 0.22;
                        kick(a, fall);
                        self.note = 210. + a.k as f32 * 25.
                    }
                    a.v.y = -a.v.y.max(0.) * 0.19;
                    let arm = Vec2::Y * r;
                    let slip = contact_velocity(a, arm).x;
                    let inv = 1. + spin_response(arm, Vec2::X, r);
                    let j = (-slip / inv).clamp(-FRICTION * fall, FRICTION * fall);
                    push_spin(a, arm, Vec2::X, j);
                    a.v.x *= 0.93
                }
                for (j, b) in prev.iter_mut().enumerate() {
                    let delta = a.p - b.p;
                    let Some((n, depth)) = shape.contact(&shapes[j], delta) else {
                        continue;
                    };
                    if let Some(drop) = &mut self.pinch
                        && drop.contact.is_none()
                        && (drop.id == a.id || drop.id == b.id)
                    {
                        drop.contact = Some((drop.age, if drop.id == a.id { a.p } else { b.p }));
                    }
                    if a.dropped || b.dropped {
                        let falling = if a.dropped { &*a } else { &*b };
                        self.impacts.push(Impact {
                            p: falling.p + Vec2::Y * R[falling.k] * 0.8,
                            age: 0.,
                            k: falling.k,
                        });
                    }
                    a.dropped = false;
                    b.dropped = false;
                    if a.k == b.k {
                        merge = Some((i, j));
                        break 'pairs;
                    }
                    let w = R[b.k].powi(2) / (r * r + R[b.k].powi(2));
                    let push = n * depth;
                    a.p += push * w;
                    b.p -= push * (1. - w);
                    let relative = a.v - b.v;
                    let speed = relative.dot(n);
                    if speed < 0. {
                        if speed < -125. {
                            a.bounce = 0.2;
                            b.bounce = 0.16;
                            kick(a, -speed);
                            kick(b, -speed);
                        }
                        let impulse = n * (-speed * 1.14) - (relative - n * speed) * 0.045;
                        a.v += impulse * w;
                        b.v -= impulse * (1. - w);
                        let t = vec2(-n.y, n.x);
                        let ra = -n * r;
                        let rb = n * R[b.k];
                        let slip = (contact_velocity(a, ra) - contact_velocity(b, rb)).dot(t);
                        let inv = 2. + spin_response(ra, t, r) + spin_response(rb, t, R[b.k]);
                        let limit = FRICTION * -speed * 1.14;
                        let j = (-slip / inv).clamp(-limit, limit);
                        push_spin(a, ra, t, j);
                        push_spin(b, rb, t, -j);
                    }
                }
            }
            if let Some((i, j)) = merge {
                shapes.swap_remove(i);
                shapes.swap_remove(j);
                let a = self.balls.swap_remove(i);
                let b = self.balls.swap_remove(j);
                let p = (a.p + b.p) * 0.5;
                let k = (a.k + 1).min(10);
                self.top = self.top.max(k);
                self.count += 2;
                self.combo = if self.chain > 0. { self.combo + 1 } else { 1 };
                self.chain = 0.78;
                let points = 5 * (k as u32) * (k as u32 + 1) * self.combo.min(5);
                self.score += points;
                self.fx.push(Burst {
                    k,
                    rescue: false,
                    p,
                    age: 0.,
                    points,
                    combo: self.combo,
                });
                self.note = 392. * 2f32.powf((k + self.combo.min(6) as usize) as f32 / 12.);
                if a.k == 10 {
                    self.won = self.mode == 2
                } else {
                    self.spawn(k, p.x, p.y);
                    shapes.push(Shape::new(k, 0.));
                    let ball = self.balls.last_mut().unwrap();
                    ball.v.y = -72.;
                    ball.bounce = 0.26
                }
            }
        }
        if self.balls.iter().zip(&shapes).any(|(b, shape)| {
            b.age > if b.k == 4 && b.dropped { 1.45 } else { 0.8 } && b.p.y + shape.min.y < 270.
        }) {
            self.danger += h
        } else {
            if danger_before > 0.75 && self.count > count_before {
                self.fx.last_mut().unwrap().rescue = true;
                self.danger = 0.;
            }
            self.danger = (self.danger - h * 3.).max(0.)
        }
        if self.danger > 1.7 || self.mode == 1 && self.time >= 60. || self.won {
            self.finish()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_are_validated_together() {
        let mut g = Game::default();
        g.restore_settings("010");
        assert!(!g.sound && g.motion && !g.guide);
        g.restore_settings("11?");
        assert!(!g.sound && g.motion && !g.guide);
    }
    #[test]
    fn preferences_survive_restart() {
        let file = std::env::temp_dir().join(format!("durian-settings-{}", std::process::id()));
        let mut g = Game::default();
        g.sound = false;
        g.guide = false;
        g.write_preferences(&file).unwrap();
        let mut new_game = Game::default();
        new_game.load_preferences(&file);
        std::fs::remove_file(file).unwrap();
        assert!(!new_game.sound && new_game.motion && !new_game.guide);
    }
    fn play() -> Game {
        let mut g = Game::default();
        g.start();
        g
    }
    #[test]
    fn landing_spins_then_settles() {
        let mut g = play();
        g.spawn(2, 360., 600.);
        for _ in 0..120 {
            g.step(1. / 120.);
        }
        assert!(g.balls[0].turn.abs() > 0.05);
        for _ in 0..1200 {
            g.step(1. / 120.);
        }
        assert!(g.balls[0].omega.abs() < 0.01);
    }
    #[test]
    fn windup_queues_only_one_release_and_impact() {
        let mut g = play();
        g.now = 0;
        g.request_drop();
        assert!(g.windup > 0.);
        assert!(g.balls.is_empty());
        for _ in 0..12 {
            g.request_drop();
            g.step(1. / 120.);
        }
        assert_eq!(g.balls.len(), 1);
        for _ in 0..120 {
            g.step(1. / 120.);
        }
        assert_eq!(g.impacts.len(), 1);
        let mut g = play();
        g.motion = false;
        g.request_drop();
        assert_eq!(g.balls.len(), 1);
    }
    #[test]
    fn hit_stop_freezes_board_but_not_time_attack() {
        let mut g = play();
        g.mode = 1;
        g.spawn(9, 350., 440.);
        g.spawn(9, 370., 440.);
        g.step(1. / 120.);
        assert_eq!(g.fx[0].k, 10);
        g.spawn(0, 250., 310.);
        g.spawn(0, 251., 310.);
        g.time = 59.995;
        g.step(1. / 120.);
        assert_eq!(g.balls.len(), 3);
        assert!(g.page == End);
    }
    #[test]
    fn merge_can_rescue_a_dangerous_pile() {
        let mut g = play();
        g.danger = 1.;
        g.spawn(1, 350., 270.);
        g.spawn(1, 370., 270.);
        g.step(1. / 120.);
        assert!(g.fx[0].rescue);
        assert_eq!(g.danger, 0.);
    }
    #[test]
    fn all_merges() {
        for i in 0..10 {
            let mut g = play();
            g.spawn(i, 350., 380.);
            g.spawn(i, 370., 380.);
            g.step(1. / 120.);
            assert_eq!(g.balls.len(), 1);
            assert_eq!(g.balls[0].k, i + 1);
            assert_eq!(g.top, i + 1);
            assert_eq!(g.count, 2)
        }
    }
    #[test]
    fn fear_lasts_until_contact_for_all_eleven_fruits() {
        for k in 0..11 {
            let mut g = play();
            g.now = k;
            g.drop_ball();
            let mut frightened = false;
            for _ in 0..220 {
                let b = g.balls[0];
                if g.pinch.map_or(b.bounce > 0., |d| d.contact.is_some()) {
                    assert!(!b.terrified());
                    break;
                }
                assert_eq!(b.terrified(), k != 4 || b.v.y >= 0.);
                frightened |= b.terrified();
                g.step(1. / 120.);
            }
            assert!(frightened && !g.balls[0].terrified(), "fruit {k}");
        }
    }
    #[test]
    fn soft_pile_contact_ends_fear() {
        let mut g = play();
        g.spawn(3, 360., 510.);
        g.now = 0;
        g.drop_ball();
        g.balls[1].p = vec2(360., 475.);
        g.step(1. / 120.);
        assert!(g.pinch.unwrap().contact.is_some());
        assert!(!g.balls[1].terrified());
    }
    #[test]
    fn drop_reaction_ends_on_landing() {
        let mut g = play();
        g.now = 3;
        g.drop_ball();
        assert!(g.balls[0].dropped && g.wait > 0.);
        for _ in 0..110 {
            g.step(1. / 120.);
        }
        assert!(!g.balls[0].dropped && g.wait < 0.);
        g.now = 3;
        g.drop_ball();
        for _ in 0..110 {
            g.step(1. / 120.);
        }
        assert!(g.chain > 0. && g.balls[0].k == 4);
    }
    #[test]
    fn chain() {
        let mut g = play();
        for i in [0, 0, 1] {
            g.spawn(i, 360., 410.)
        }
        g.step(1. / 120.);
        assert_eq!(g.combo, 2);
        assert_eq!(g.score, 70);
    }
    #[test]
    fn daily() {
        let mut g = play();
        g.mode = 3;
        g.start();
        let sample = (g.seed, g.now, g.next);
        g.drop_ball();
        g.start();
        assert_eq!(sample, (g.seed, g.now, g.next));
        assert_eq!(g.balls.len(), 5)
    }
    #[test]
    fn timed_pause() {
        let mut g = play();
        g.mode = 1;
        g.time = 59.99;
        g.go(Pause);
        g.step(0.02);
        assert_eq!(g.time, 59.99);
        g.go(Play);
        g.step(0.02);
        assert_eq!(g.page, End)
    }
    #[test]
    fn double() {
        let mut g = play();
        g.mode = 2;
        g.spawn(10, 280., 500.);
        g.spawn(10, 440., 500.);
        g.step(0.01);
        assert!(g.won);
        assert_eq!(g.page, End)
    }
    #[test]
    fn live_round() {
        let mut g = play();
        for i in 0..500 {
            g.x = 230. + ((i * 71) % 250) as f32;
            g.drop_ball();
            for _ in 0..65 {
                g.step(1. / 120.);
            }
            if g.page == End {
                break;
            }
            assert!(g.balls.iter().all(|b| b.p.is_finite() && b.p.y <= 643.));
        }
        assert_eq!(g.page, End);
        assert!(g.score > 0)
    }
}

#[cfg(test)]
mod drop_tests {
    use super::*;
    #[test]
    fn practice_cycles_the_roster_without_scoring() {
        let mut g = Game::default();
        g.mode = PRACTICE;
        g.start();
        for n in 0..11 {
            let k = (n + 4) % 11;
            assert_eq!(g.now, k);
            g.drop_ball();
            assert_eq!(g.balls.len(), 1);
            assert_eq!(g.balls[0].k, k);
            for _ in 0..180 {
                g.step(1. / 120.);
            }
            assert_eq!(g.score, 0);
            assert_eq!(g.page, Play);
        }
    }
    #[test]
    fn star_reaches_apex_and_falls_on_guide() {
        let mut g = Game::default();
        g.start();
        g.now = 4;
        g.x = 310.;
        g.drop_ball();
        for _ in 0..60 {
            g.step(1. / 120.);
        }
        let p = g.balls[0].p;
        assert!((33.0..52.0).contains(&p.y));
        assert_eq!(p.x, 310.);
        g.drop_ball();
        assert_eq!(g.balls.len(), 1);
        for _ in 0..86 {
            g.step(1. / 120.);
        }
        assert!(g.balls[0].p.y > 270. && g.balls[0].v.y > 0.);
        assert_eq!(g.danger, 0.);
    }
}
