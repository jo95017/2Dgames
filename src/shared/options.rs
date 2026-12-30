//! Command-line options shared by every game.

use std::path::PathBuf;

/// Draws at 1920x1080, which a Raspberry Pi 5 holds at 60 frames a second.
pub const RENDER_SCALE: f32 = 1.5;

pub const USAGE: &str = "\
Options:
  --fullscreen        start full screen
  --mute              no sound
  --render-scale X    internal resolution as a multiple of 1280x720, 0.5 to 3
                      (default 1.5)
  --seed N            random seed
  --skill N           skill level to start with, 1 to 5 (default: the last
                      one chosen)
  --autopilot         the game flies itself (for testing)
  --screen NAME       open on one screen (for testing); each game lists its own names
  --stats             print the CPU time, shape batches and corners of a frame on exit
  --capture FILE.png  run without waiting for real time, save frames, then exit
  --at S[,S...]       game times in seconds to capture (default 2)
  --help              show this text";

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub fullscreen: bool,
    pub mute: bool,
    pub render_scale: f32,
    pub seed: u64,
    /// None starts at the level chosen last time.
    pub skill: Option<u8>,
    pub autopilot: bool,
    pub screen: Option<String>,
    pub stats: bool,
    pub capture: Option<PathBuf>,
    /// Ascending game times, in seconds.
    pub capture_at: Vec<f32>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            fullscreen: false,
            mute: false,
            render_scale: RENDER_SCALE,
            seed: 1,
            skill: None,
            autopilot: false,
            screen: None,
            stats: false,
            capture: None,
            capture_at: vec![2.0],
        }
    }
}

impl Options {
    /// Whether this run is for testing or for pictures, and so must save nothing.
    pub fn is_test(&self) -> bool {
        self.autopilot || self.capture.is_some() || self.screen.is_some()
    }

    /// Reads the process arguments. Prints help or an error and exits when asked to
    /// or when an argument is wrong.
    pub fn from_env() -> Self {
        let refuse = |error: String| -> ! {
            eprintln!("{error}\n\n{USAGE}");
            std::process::exit(2)
        };
        let args: Vec<String> = std::env::args_os()
            .skip(1)
            .map(|arg| arg.into_string())
            .collect::<Result<_, _>>()
            .unwrap_or_else(|arg| refuse(format!("{} is not valid text", arg.display())));

        if args.iter().any(|arg| arg == "--help" || arg == "-h") {
            println!("{USAGE}");
            std::process::exit(0);
        }

        Self::parse(&args).unwrap_or_else(|error| refuse(error))
    }

    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self::default();
        let mut args = args.iter();

        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));

            match arg.as_str() {
                "--fullscreen" => options.fullscreen = true,
                "--mute" => options.mute = true,
                "--autopilot" => options.autopilot = true,
                "--stats" => options.stats = true,
                "--screen" => options.screen = Some(value()?.clone()),
                "--skill" => {
                    let level = value()?
                        .parse()
                        .ok()
                        .filter(|skill| (1..=5).contains(skill))
                        .ok_or("--skill must be from 1 to 5")?;
                    options.skill = Some(level);
                }
                "--render-scale" => {
                    options.render_scale = number(arg, value()?)?;
                    if !(0.5..=3.0).contains(&options.render_scale) {
                        return Err("--render-scale must be from 0.5 to 3".into());
                    }
                }
                "--seed" => {
                    options.seed = value()?
                        .parse()
                        .map_err(|_| "--seed must be a whole number".to_string())?;
                }
                "--capture" => options.capture = Some(picture(value()?)?),
                "--at" => {
                    options.capture_at = value()?
                        .split(',')
                        .map(|time| number(arg, time))
                        .collect::<Result<_, _>>()?;
                    options.capture_at.sort_by(f32::total_cmp);
                }
                _ => return Err(format!("unknown option {arg}")),
            }
        }

        Ok(options)
    }
}

/// Where to save a picture. The name's ending decides the kind of file, and only PNG works.
fn picture(text: &str) -> Result<PathBuf, String> {
    let file = PathBuf::from(text);
    let is_png = file
        .extension()
        .is_some_and(|kind| kind.eq_ignore_ascii_case("png"));
    if is_png {
        Ok(file)
    } else {
        Err(format!("--capture: '{text}' must end in .png"))
    }
}

/// A finite number, zero or above.
fn number(option: &str, text: &str) -> Result<f32, String> {
    text.trim()
        .parse::<f32>()
        .ok()
        .filter(|number| number.is_finite() && *number >= 0.0)
        .ok_or(format!("{option}: '{text}' is not a valid number"))
}
