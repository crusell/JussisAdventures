//! Developer tools: command line options, screenshots, overlay and autopilot.

pub mod autopilot;
mod overlay;
mod screenshots;

use crate::{
    characters::prototype::{self, MODELS},
    rendering::GraphicsSettings,
};
use bevy::{
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
};
use std::path::{Path, PathBuf};

/// What was asked for on the command line.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Options {
    pub world: String,
    pub seed: Option<u64>,
    pub hour: f32,
    pub graphics: String,
    /// Show one of the unanimated 3D models instead of the animated Jussi.
    pub prototype: Option<usize>,
    /// Change the model with keys while playing.
    pub compare: bool,
    pub normal_map: bool,
    pub level_paws: bool,
    pub screenshot: Option<String>,
    pub out: PathBuf,
    pub autoplay: bool,
    pub benchmark: bool,
    pub debug: bool,
    pub free_camera: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            world: "garden".into(),
            seed: None,
            hour: 17.5,
            graphics: "high".into(),
            prototype: None,
            compare: false,
            normal_map: true,
            level_paws: true,
            screenshot: None,
            out: "screenshots".into(),
            autoplay: false,
            benchmark: false,
            debug: false,
            free_camera: false,
        }
    }
}

pub const HELP: &str = "\
Jussi's Adventures

  --world NAME         World to load (garden)
  --graphics PRESET    low, medium, high or ultra (high)
  --time-of-day HH:MM  Position of the sun, 05:00 to 21:00 (17:30)
  --compare            Compare 3D models of Jussi while playing (keys 1 2 3 N G)
  --jussi-model NAME   animated, prototype1, prototype2, tripo50k or tripo25k (animated)
  --seed NUMBER        Change the random details of the world

For developers:
  --screenshot NAME    Save one view, or 'all', as PNG and quit
  --out FOLDER         Where screenshots go (screenshots)
  --autoplay           Let the computer play to victory, restart, and quit
  --benchmark          Measure frame times during a run through the garden
  --no-normal-map      Show 3D models without their fine relief
  --raw-paws           Do not level the paws of 3D models
  --debug              Show the performance overlay (F3)
  --free-camera        Fly with I J K L U O (F4)";

impl Options {
    /// Nobody is holding the controls.
    pub fn automated(&self) -> bool {
        self.screenshot.is_some() || self.autoplay || self.benchmark
    }

    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut o = Self::default();
        let mut args = args.into_iter();
        while let Some(a) = args.next() {
            let mut value = || args.next().ok_or(format!("{a} needs a value"));
            match a.as_str() {
                "--world" => o.world = value()?,
                "--seed" => {
                    o.seed = Some(
                        value()?
                            .parse()
                            .map_err(|_| "--seed must be a whole number")?,
                    )
                }
                "--time-of-day" => o.hour = parse_hour(&value()?)?,
                "--graphics" => {
                    o.graphics = value()?;
                    if GraphicsSettings::preset(&o.graphics).is_none() {
                        return Err("--graphics must be low, medium, high or ultra".into());
                    }
                }
                "--jussi-model" => {
                    o.prototype = match value()?.as_str() {
                        "animated" => None,
                        "prototype" => Some(0),
                        name => Some(prototype::find(name).ok_or_else(|| {
                            let names = MODELS.map(|m| m.name).join(", ");
                            format!("--jussi-model must be animated, {names}")
                        })?),
                    }
                }
                "--compare" => {
                    o.compare = true;
                    o.prototype = o.prototype.or(Some(prototype::PRIMARY));
                }
                "--no-normal-map" => o.normal_map = false,
                "--raw-paws" => o.level_paws = false,
                "--screenshot" => {
                    let name = value()?;
                    if !screenshots::exists(&name) {
                        return Err(format!(
                            "Unknown view '{name}'. Try: all, compare, {}",
                            screenshots::names()
                        ));
                    }
                    o.screenshot = Some(name);
                }
                "--out" => o.out = value()?.into(),
                "--autoplay" => o.autoplay = true,
                "--benchmark" => o.benchmark = true,
                "--debug" => o.debug = true,
                "--free-camera" => o.free_camera = true,
                "--help" | "-h" => return Err(HELP.into()),
                _ => return Err(format!("Unknown option {a}\n\n{HELP}")),
            }
        }
        Ok(o)
    }
}

fn parse_hour(s: &str) -> Result<f32, String> {
    let (h, m) = s.split_once(':').unwrap_or((s, "0"));
    match (h.parse::<f32>(), m.parse::<f32>()) {
        (Ok(h), Ok(m)) if (5.0..=21.0).contains(&(h + m / 60.0)) => Ok(h + m / 60.0),
        _ => Err("--time-of-day must look like 17:00, between 05:00 and 21:00".into()),
    }
}

/// Automated runs draw into this image instead of the window, so they always
/// have the same size and do not depend on the window being visible.
#[derive(Resource)]
pub struct Offscreen(pub Handle<Image>);

impl Offscreen {
    pub fn new(images: &mut Assets<Image>, size: UVec2) -> Self {
        Self(images.add(Image::new_target_texture(
            size.x,
            size.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        )))
    }

    pub fn photograph(&self, commands: &mut Commands, folder: &Path, name: &str) {
        if let Err(e) = std::fs::create_dir_all(folder) {
            error!("Cannot create {}: {e}", folder.display());
            return;
        }
        commands
            .spawn(Screenshot::image(self.0.clone()))
            .observe(save_to_disk(folder.join(format!("{name}.png"))));
    }
}

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        let options = app.world().resource::<Options>().clone();
        app.add_plugins(overlay::OverlayPlugin);
        if options.screenshot.is_some() {
            app.add_plugins(screenshots::ScreenshotPlugin);
        }
        if options.autoplay || options.benchmark {
            app.add_plugins(autopilot::AutopilotPlugin);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Options, String> {
        Options::parse(s.split_whitespace().map(String::from))
    }

    #[test]
    fn options_are_understood() {
        let o = parse("--time-of-day 17:30 --graphics low --seed 7 --screenshot all").unwrap();
        assert_eq!(
            (o.hour, o.graphics.as_str(), o.seed),
            (17.5, "low", Some(7))
        );
        assert!(o.automated());
        assert!(!parse("").unwrap().automated());
        assert!(
            parse("").unwrap().prototype.is_none(),
            "the animated Jussi is the default"
        );
        assert_eq!(parse("--jussi-model prototype").unwrap().prototype, Some(0));
        assert_eq!(
            parse("--jussi-model prototype2").unwrap().prototype,
            Some(1)
        );
        let compare = parse("--compare").unwrap();
        assert_eq!(
            MODELS[compare.prototype.unwrap()].name,
            "tripo50k",
            "the comparison starts with the main candidate"
        );
    }

    #[test]
    fn mistakes_are_explained() {
        assert!(parse("--graphics shiny").is_err());
        assert!(parse("--time-of-day 03:00").is_err());
        assert!(parse("--jussi-model cat").is_err());
        assert!(parse("--seed").is_err());
        assert!(parse("--screenshot nowhere").is_err());
    }
}
