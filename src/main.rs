use bevy::prelude::*;
mod art;
mod blink;
mod draw;
mod game;
mod shape;
use Page::*;
use art::*;
use game::*;
use shape::Shape;
fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Durian Drop".into(),
                        resolution: (720, 720).into(),
                        resizable: cfg!(target_arch = "wasm32"),
                        #[cfg(target_arch = "wasm32")]
                        canvas: Some("#game".into()),
                        #[cfg(target_arch = "wasm32")]
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(bevy::audio::AudioPlugin {
                    global_volume: bevy::audio::Volume::Linear(0.09).into(),
                    ..default()
                }),
        )
        .init_resource::<Game>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, physics)
        .insert_resource(Time::<Fixed>::from_hz(120.))
        .add_systems(Update, (input, draw::paint, review).chain())
        .run();
}
fn physics(mut g: ResMut<Game>, t: Res<Time<Fixed>>) {
    g.step(t.delta_secs())
}
type Button = (f32, f32, f32, f32);
fn buttons(p: Page) -> Vec<Button> {
    let rows = |y: f32, h: f32, w: f32, b: f32, n: usize| {
        (0..n).map(|i| (360., y + i as f32 * h, w, b)).collect()
    };
    match p {
        Title => rows(553., 34.5, 170., 28., 4),
        Mode => vec![
            (244., 254., 212., 223.),
            (476., 254., 212., 223.),
            (244., 496., 212., 223.),
            (476., 496., 212., 223.),
            (360., 644., 206., 35.),
            (553., 644., 154., 35.),
        ],
        Pause => rows(313., 46., 215., 37., 5),
        End => rows(539., 40., 220., 32., 3),
        Board => vec![
            (246., 180., 104., 34.),
            (360., 180., 104., 34.),
            (474., 180., 104., 34.),
            (289., 640., 130., 34.),
            (431., 640., 130., 34.),
        ],
        Help => vec![(360., 653., 195., 33.), (569., 653., 166., 33.)],
        Roster => vec![(360., 650., 198., 36.)],
        Options => rows(290., 65., 280., 46., 4),
        Play => vec![],
    }
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    fn durian_pointer() -> i32;
}
fn input(
    mut g: ResMut<Game>,
    keys: Res<ButtonInput<KeyCode>>,
    #[cfg(not(target_arch = "wasm32"))] mouse: Res<ButtonInput<MouseButton>>,
    #[cfg(not(target_arch = "wasm32"))] window: Single<&Window>,
    pads: Query<&Gamepad>,
    t: Res<Time>,
    mut cmd: Commands,
    mut tones: ResMut<Assets<Pitch>>,
) {
    use GamepadButton::{DPadDown, DPadLeft, DPadRight, DPadUp, East, North, South, Start};
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Backspace, Enter, Escape, KeyA, KeyB, KeyD,
        KeyP, KeyR, KeyS, KeyW, KeyY, Space,
    };
    let key = |k| keys.just_pressed(k);
    let pad = |k| pads.iter().any(|p| p.just_pressed(k));
    #[cfg(not(target_arch = "wasm32"))]
    let click = mouse.just_pressed(MouseButton::Left);
    let ok = key(Enter) || key(Space) || key(KeyA) && g.page != Play || pad(South);
    let back = key(Escape) || key(KeyB) || key(Backspace) || pad(East) || pad(Start) || key(KeyP);
    if std::env::var_os("DURIAN_REVIEW").is_some() {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let pos = window.cursor_position().unwrap_or(g.mouse);
    // The browser reports pointer coordinates relative to the displayed canvas,
    // independently of the device's backing pixel ratio. Consume each tap once.
    #[cfg(target_arch = "wasm32")]
    let (pos, click) = {
        let state = durian_pointer();
        if state < 0 {
            (g.mouse, false)
        } else {
            (
                vec2((state & 1023) as f32, ((state >> 10) & 1023) as f32),
                state & (1 << 20) != 0,
            )
        }
    };
    let moved = pos != g.mouse;
    g.mouse = pos;
    if g.page == Play {
        if g.mode == PRACTICE && g.wait <= 0. && g.windup <= 0. {
            let selected = if click && pos.x > 525. && pos.y < 258. {
                WHEEL
                    .iter()
                    .chain([(616, 95)].iter())
                    .enumerate()
                    .filter_map(|(i, &(x, y))| {
                        let d = pos.distance(vec2(x as f32, y as f32));
                        (d <= if i == 10 { 33. } else { 20. }).then_some((i, d))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i)
            } else if key(ArrowUp) || pad(DPadUp) {
                Some((g.now + 1) % 11)
            } else if key(ArrowDown) || pad(DPadDown) {
                Some((g.now + 10) % 11)
            } else {
                None
            };
            if let Some(k) = selected {
                g.pinch = None;
                g.now = k;
                g.next = (k + 1) % 11;
                g.clamp_aim();
                return;
            }
        }
        let dir = (keys.pressed(ArrowRight)
            || keys.pressed(KeyD)
            || pads.iter().any(|p| p.pressed(DPadRight))) as i32
            - (keys.pressed(ArrowLeft)
                || keys.pressed(KeyA)
                || pads.iter().any(|p| p.pressed(DPadLeft))) as i32;
        let stick = pads.iter().next().map_or(0., |p| p.left_stick().x);
        let last_x = g.x;
        if moved || click {
            g.x = pos.x
        }
        g.x += (dir as f32 + if stick.abs() > 0.15 { stick } else { 0. }) * 345. * t.delta_secs();
        g.clamp_aim();
        if g.windup > 0. {
            g.x = last_x;
        } else if g.x != last_x {
            g.idle = 0.;
        }
        if back || click && pos.y > 678. && pos.x > 462. {
            g.go(Pause)
        } else if key(KeyR) || key(KeyY) || pad(North) || click && pos.y > 678. && pos.x > 348. {
            g.start()
        } else if ok || click || key(ArrowDown) && g.mode != PRACTICE {
            g.request_drop()
        }
    } else {
        let list = buttons(g.page);
        let hit = list
            .iter()
            .position(|&(x, y, w, h)| (x - pos.x).abs() < w / 2. && (y - pos.y).abs() < h / 2.);
        let mut d = 0;
        if key(ArrowUp) || key(KeyW) || pad(DPadUp) {
            d = if g.page == Mode { -2 } else { -1 }
        }
        if key(ArrowDown) || key(KeyS) || pad(DPadDown) {
            d = if g.page == Mode { 2 } else { 1 }
        }
        if key(ArrowLeft) || pad(DPadLeft) {
            d = -1
        }
        if key(ArrowRight) || pad(DPadRight) {
            d = 1
        }
        if d != 0 {
            g.sel = (g.sel as i32 + d).rem_euclid(list.len() as i32) as usize;
            g.note = 600.;
        }
        if (moved || click)
            && let Some(i) = hit
        {
            g.sel = i
        }
        if g.page == Board && g.sel < 3 {
            g.tab = g.sel
        }
        let i = g.sel;
        if back {
            let target = match g.page {
                Pause => Play,
                Roster => Help,
                Help | Options | Board => g.back,
                _ => Title,
            };
            g.go(target)
        } else if ok
            || click && hit.is_some()
            || g.page == Title && (click || d == 0 && keys.get_just_pressed().next().is_some())
        {
            g.note = 650.;
            match g.page {
                Title => {
                    g.back = Title;
                    g.go([Mode, Help, Board, Options][i])
                }
                Mode => {
                    if i == 4 {
                        g.go(Title)
                    } else {
                        g.mode = i;
                        g.start()
                    }
                }
                Roster => g.go(Help),
                Help if i == 1 => g.go(Roster),
                Help => {
                    let p = g.back;
                    g.go(p)
                }
                Pause => {
                    g.back = Pause;
                    if i == 1 {
                        g.start()
                    } else {
                        g.go([Play, Play, Help, Options, Title][i])
                    }
                }
                Options => {
                    match i {
                        0 => g.sound = !g.sound,
                        1 => g.motion = !g.motion,
                        2 => g.guide = !g.guide,
                        _ => {
                            let p = g.back;
                            g.go(p)
                        }
                    }
                    if i < 3 {
                        g.save_settings();
                    }
                }
                Board => match i {
                    3 => g.go(Title),
                    4 => g.read(),
                    _ => g.tab = i,
                },
                End => match i {
                    0 => g.start(),
                    1 => {
                        g.back = End;
                        g.go(Board)
                    }
                    _ => g.go(Title),
                },
                _ => {}
            }
        }
    }
    if g.note > 0. && g.sound {
        cmd.spawn((
            AudioPlayer(tones.add(Pitch::new(g.note, std::time::Duration::from_millis(83)))),
            PlaybackSettings::DESPAWN,
        ));
    }
    g.note = 0.;
}
#[cfg(target_arch = "wasm32")]
fn review(mut frames: Local<u32>) {
    if *frames < 5 {
        *frames += 1;
        if *frames == 5 {
            if let (Some(window), Ok(ready)) =
                (web_sys::window(), web_sys::Event::new("durian-ready"))
            {
                let _ = window.dispatch_event(&ready);
            }
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn review(
    mut n: Local<u32>,
    mut sampled: Local<[bool; 13]>,
    time: Res<Time>,
    mut cmd: Commands,
    mut g: ResMut<Game>,
    mut exit: MessageWriter<AppExit>,
) {
    if std::env::var_os("DURIAN_REVIEW").is_none() {
        return;
    }
    *n += 1;
    if std::env::var("DURIAN_REVIEW").as_deref() == Ok("poses") {
        if *n == 1 {
            cmd.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1. / 20.),
            ));
        }
        let index = (*n / 10) as usize;
        if index < 11 {
            match *n % 10 {
                1 => {
                    g.mode = PRACTICE;
                    g.start();
                    g.now = index;
                    g.next = (index + 1) % 11;
                }
                4 => g.drop_ball(),
                3 | 7 => {
                    if index == 4 && *n % 10 == 7 {
                        for _ in 0..40 {
                            g.step(1. / 120.);
                        }
                    }
                    cmd.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                        .observe(bevy::render::view::screenshot::save_to_disk(format!(
                            "pose-{index}-{}.png",
                            *n % 10
                        )));
                }
                8 if index == 4 => {
                    cmd.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                        .observe(bevy::render::view::screenshot::save_to_disk("star.png"));
                }
                _ => {}
            }
        } else if *n == 120 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if std::env::var("DURIAN_REVIEW").as_deref() == Ok("hands") {
        match *n {
            1 => cmd.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(40),
            )),
            3 => g.go(Roster),
            9 => {
                g.start();
                g.now = 2;
                g.next = 0;
                g.spawn(7, 360., 598.);
            }
            15 => g.drop_ball(),
            27 => {
                g.x = 206.;
            }
            34 => {
                g.drop_ball();
                g.next = 2;
            }
            47 => {
                g.now = 3;
                g.x = 503.;
            }
            56 => g.drop_ball(),
            69 => g.go(Roster),
            84 => {
                exit.write(AppExit::Success);
            }
            _ => {}
        }
        if [7, 12, 18, 22, 32, 37, 52, 59, 77].contains(&*n) {
            cmd.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(format!(
                    "hands{}.png",
                    *n
                )));
        }
        return;
    }
    if std::env::var("DURIAN_REVIEW").as_deref() == Ok("blink") {
        if *n == 1 {
            cmd.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(50),
            ));
        }
        if *n > 5 {
            for (i, seen) in sampled.iter_mut().enumerate() {
                if !*seen && blink::group(time.elapsed_secs(), i as u32, 13) {
                    *seen = true;
                    cmd.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                        .observe(bevy::render::view::screenshot::save_to_disk(format!(
                            "blink{i}.png"
                        )));
                }
            }
        }
        if *n == 112 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if std::env::var("DURIAN_REVIEW").as_deref() == Ok("motion") {
        if *n == 1 {
            cmd.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1. / 20.),
            ));
        }
        if *n == 5 {
            g.start();
            g.now = 3;
            g.next = 2;
            g.spawn(3, 360., 618.);
        }
        if *n == 10 {
            g.drop_ball();
        }
        if [12, 19, 28].contains(&*n) {
            cmd.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(format!(
                    "motion{}.png",
                    *n
                )));
        }
        if *n == 39 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if *n % 25 == 15 {
        cmd.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(format!(
                "check{}.png",
                *n / 25
            )));
    }
    match *n {
        25 => {
            g.start();
            g.now = 0;
            g.next = 1;
            g.score = 3140;
            g.top = 10;
            g.count = 124;
            for k in 0..11 {
                g.spawn(k, 215. + (k % 5) as f32 * 70., 600. - (k / 5) as f32 * 127.)
            }
        }
        50 => g.go(Pause),
        75 => {
            g.record = g.score > g.best(2).0;
            g.go(End)
        }
        100 => g.go(Board),
        125 => g.go(Mode),
        150 => g.go(Help),
        175 => {
            g.start();
            g.mode = 2;
            g.now = 3;
        }
        200 => g.go(Options),
        225 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
