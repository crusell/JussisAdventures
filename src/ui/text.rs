//! Every word the player can read, in one place, ready for Swedish later.

pub const TITLE: &str = "Jussi's Adventures";
pub const SUBTITLE: &str = "The Quest for the Golden Tennis Ball";
pub const WORLD: &str = "Jussi's Garden";
pub const OBJECTIVE: &str = "Find all the tennis balls!";
pub const CONTROLS: &str =
    "WASD  run     Mouse  look     Shift  sprint     Space  jump     C  sit     Esc  pause";
pub const PAUSED: &str = "Taking a breather";
pub const RESUME: &str = "Keep playing";
pub const RESTART: &str = "Start over";
pub const QUIT: &str = "Quit";
pub const VICTORY: &str = "Good boy, Jussi!";
pub const PLAY_AGAIN: &str = "Play again";
pub const KEEP_EXPLORING: &str = "Keep exploring";

pub fn victory_line(count: usize, seconds: f32) -> String {
    let s = seconds as u32;
    format!("All {count} tennis balls found in {}:{:02}", s / 60, s % 60)
}

/// A few words of praise after each ball.
pub fn praise(found: usize, total: usize) -> String {
    let left = total - found;
    match (found, left) {
        (1, _) => "A tennis ball! The best thing in the world!".into(),
        (_, 0) => "That was the last one!".into(),
        (_, 1) => "Only one left. Sniff, sniff...".into(),
        (5, _) => "Halfway! Tail at full speed.".into(),
        (n, _) if n % 2 == 0 => "Got it!".into(),
        _ => "Another one!".into(),
    }
}
