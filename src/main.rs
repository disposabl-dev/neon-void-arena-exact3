//! The game in a window: `cargo run`. `cargo run -- --held --ticks 60 --hash` runs
//! it with no window and prints the hash it ran to.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use exact_game_native::{run, Options, Start};
    use neon_void_arena_exact3::{bindings, Args, TheGame, IDENTITY, SEED};
    use exact_game_web::WebGame;

    let start = Start::new(IDENTITY, Args::default())
        .seed(SEED)
        .producers(<TheGame as WebGame>::producers);
    run::<TheGame>(Options {
        title: "Neon Void Arena Exact3",
        start,
        bindings: Some(bindings()),
        size: [640.0, 360.0],
    })
}

#[cfg(target_arch = "wasm32")]
fn main() {}
