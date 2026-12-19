//! Neon Void Arena (Exact 3 Edition): 2D deterministic wave survival arcade game.
//! Pilot the neon craft (WASD/Arrows) and unleash plasma shockwaves (Space) to shatter waves.
#![forbid(unsafe_code)]

use exact_game_2d::Shape;
use exact_game_core::math::{Pose, Vec2, Vec3};
use exact_game_core::*;
use exact_game_render_core::Place;
use exact_game_web::{Renderer, WebGame};

pub const IDENTITY: Identity = Identity {
    logic: 0x0e00_a2e0_0003_0001,
    content: 1,
};

pub const SEED: u64 = 4003;

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Args {
    pub paused: bool,
    pub speed: u8,
}

impl Default for Args {
    fn default() -> Self {
        Self { paused: false, speed: 6 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]
pub struct Ship {
    pub x: i32,
    pub y: i32,
    pub pulse_cd: u16,
    pub pulse_radius: u16,
    pub score: u32,
    pub wave: u16,
    pub drones_left: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]
pub struct WaveCleared {
    pub wave: u16,
    pub score: u32,
}

components! {
    saved: [Ship],
}

pub const ARENA_X: i32 = 176;
pub const ARENA_Y: i32 = 96;

pub struct TheGame;

impl Game for TheGame {
    type Args = Args;

    fn registration() -> Registration {
        Registration::new()
            .hz(60)
            .pause("paused")
            .list(list())
            .list(exact_game_2d::list())
            .list(exact_game_render_core::list())
    }

    fn setup(world: &mut World, _: &Args) {
        world.spawn((
            Ship { x: 0, y: 0, pulse_cd: 0, pulse_radius: 0, score: 0, wave: 1, drones_left: 4 },
            Transform(Pose::IDENTITY),
        ));
    }

    fn tick(world: &mut World, input: &Input, args: &Args) {
        let player = input.player(Player(0));
        let active = |a| player.held(a) || player.pressed(a);
        let dx = i32::from(active("right")) - i32::from(active("left"));
        let dy = i32::from(active("up")) - i32::from(active("down"));
        let fire = player.pressed("pulse");

        let found = {
            let mut q = world.query::<&Ship>();
            q.iter().next().map(|(e, s)| (e, *s))
        };
        let Some((entity, was)) = found else { return };

        let speed = i32::from(args.speed);
        let x = (was.x + dx * speed).clamp(-ARENA_X, ARENA_X);
        let y = (was.y + dy * speed).clamp(-ARENA_Y, ARENA_Y);
        let mut pulse_cd = was.pulse_cd.saturating_sub(1);
        let mut pulse_radius = if was.pulse_radius > 0 && was.pulse_radius < 48 {
            was.pulse_radius + 6
        } else {
            0
        };
        let mut score = was.score;
        let mut wave = was.wave;
        let mut drones_left = was.drones_left;

        if fire && pulse_cd == 0 {
            pulse_cd = 12;
            pulse_radius = 12;
            drones_left = drones_left.saturating_sub(2);
            score = score.saturating_add(250 * u32::from(wave));
            if drones_left == 0 {
                wave = wave.saturating_add(1);
                drones_left = 2 + wave * 2;
                world.emit("wave_cleared", WaveCleared { wave, score });
            }
        }

        let next = Ship { x, y, pulse_cd, pulse_radius, score, wave, drones_left };
        *world.require_mut::<Ship>(entity) = next;
        let t = &mut world.require_mut::<Transform>(entity).0.translation;
        t.x = next.x as f32 / 64.0;
        t.y = next.y as f32 / 64.0;
    }

    fn view(read: &Read, view: &mut ViewTick) {
        let [w, h] = view.size_pixels();
        let aspect = w.max(1) as f32 / h.max(1) as f32;
        let height = (2.0 * (ARENA_X as f32 / 64.0 + 1.0) / aspect).max(4.4);
        view.camera(Camera::new(Pose::IDENTITY, Lens::orthographic(height)));

        let void_bg = [10, 14, 30, 255];
        let grid_line = [26, 46, 84, 255];
        let cyan = [34, 211, 238, 255];
        let magenta = [236, 72, 153, 255];
        let white = [240, 249, 255, 255];

        let field = Vec2::new(height * aspect, height) * 0.5;
        view.instance("bg").look(Shape::rounded_box(field, 0.0, void_bg).layer(-2));
        view.instance("ring-outer").look(Shape::ring(2.1, 0.03, grid_line).layer(-1));
        view.instance("ring-inner").look(Shape::ring(1.05, 0.03, grid_line).layer(-1));

        read.query::<&Ship>().for_each_entity(|entity, ship| {
            view.look(entity, Shape::circle(0.28, cyan).outline(0.05, white).layer(3));
            if ship.pulse_radius > 0 {
                let r = ship.pulse_radius as f32 / 24.0;
                view.instance("pulse-ring")
                    .look(Place(Pose { translation: Vec3::new(ship.x as f32 / 64.0, ship.y as f32 / 64.0, 0.0), ..Pose::IDENTITY }))
                    .look(Shape::ring(r, 0.06, magenta).layer(2));
            }
            for i in 0..ship.drones_left.min(8) {
                let angle = i as f32 * 0.785;
                let dx = (angle.cos() * 1.9).clamp(-2.6, 2.6);
                let dy = (angle.sin() * 1.2).clamp(-1.4, 1.4);
                view.instance(&format!("drone-{i}"))
                    .look(Place(Pose { translation: Vec3::new(dx, dy, 0.0), ..Pose::IDENTITY }))
                    .look(Shape::rounded_box(Vec2::new(0.16, 0.16), 0.04, magenta).outline(0.03, white).layer(2));
            }
        });
    }
}

impl WebGame for TheGame {
    fn producers(renderer: &mut Renderer) {
        let atlas = exact_game_2d::Atlas::flat(1, 1, &[[255; 4]]);
        renderer.add(exact_game_2d::Sprites::new(atlas).shapes());
    }
    fn identity() -> Identity { IDENTITY }
}

#[cfg(target_arch = "wasm32")]
exact_game_web::export!(TheGame);

#[cfg(not(target_arch = "wasm32"))]
pub fn bindings() -> exact_game_native::Bindings {
    let mut bindings = exact_game_native::Bindings::new();
    for (action, key) in [
        ("left", "ArrowLeft"), ("left", "KeyA"),
        ("right", "ArrowRight"), ("right", "KeyD"),
        ("up", "ArrowUp"), ("up", "KeyW"),
        ("down", "ArrowDown"), ("down", "KeyS"),
        ("pulse", "Space"),
    ] {
        bindings.bind_action(Player(0), action, key).expect("distinct keys");
    }
    bindings
}
