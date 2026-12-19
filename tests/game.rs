use exact_game_core::{Player, Read};
use exact_game_scenario::{Condition, ConditionValue, Expect, PlayerStart, Scenario, Start, Step, ViewStart};
use neon_void_arena_exact3::{Args, Ship, TheGame, IDENTITY, SEED};

fn start() -> Start {
    Start::new(&Args::default(), SEED, IDENTITY)
        .player(PlayerStart::new(Player(0), &["left", "right", "up", "down", "pulse"]))
        .view(ViewStart::new(0, 640.0, 360.0, 1.0))
}

fn cleared_wave_1(read: &Read) -> ConditionValue {
    let s = read.query::<&Ship>().iter().next().map(|(_, s)| *s).expect("ship");
    ConditionValue::new(s.wave >= 2 && s.score >= 500, format!("wave={}, score={}", s.wave, s.score))
}

pub fn drive() -> Scenario {
    Scenario::new("pilot clears wave 1 with plasma pulses", start())
        .step(Step::hold(Player(0), "right", 6))
        .step(Step::press(Player(0), "pulse"))
        .step(Step::advance(14))
        .step(Step::press(Player(0), "pulse"))
        .step(Step::save_load())
        .step(Step::advance(6))
}

#[test]
fn two_pulses_clear_first_wave() {
    drive()
        .expect(Expect::world(Condition::new("wave 2 reached", cleared_wave_1)))
        .run::<TheGame>()
        .assert();
}
