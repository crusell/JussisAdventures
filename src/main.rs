use jussis_adventures::{debug::Options, game};
use std::process::ExitCode;

fn main() -> ExitCode {
    let app = Options::parse(std::env::args().skip(1)).and_then(game);
    match app {
        Ok(mut app) => match app.run() {
            bevy::app::AppExit::Success => ExitCode::SUCCESS,
            bevy::app::AppExit::Error(_) => ExitCode::FAILURE,
        },
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
