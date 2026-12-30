//! Notes about crashes and freezes, kept in a small text file beside the high scores.
//!
//! A crash leaves a message, but a freeze leaves nothing. So a second thread watches the
//! window's loop, and when the loop stops it writes down what the game was doing.

use std::fs;
use std::io::Write;
use std::panic;
use std::path::Path;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const FILE: &str = "problems.txt";

/// Seconds without a new frame that count as a freeze.
const FROZEN: u32 = 5;

/// A file longer than this is started afresh, so that it never fills the disk.
const LONGEST_FILE: u64 = 256 * 1024;

/// What the window's loop is busy with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doing {
    Opening,
    Playing,
    Drawing,
    /// Handing the picture to the screen, and hearing of keys and the mouse.
    Window,
}

const ALL: [(Doing, &str); 4] = [
    (Doing::Opening, "opening the game"),
    (Doing::Playing, "working out the game's next step"),
    (Doing::Drawing, "drawing the picture"),
    (
        Doing::Window,
        "showing the picture on the screen, or waiting for the keyboard and mouse",
    ),
];

static BEATS: AtomicU64 = AtomicU64::new(0);
static DOING: AtomicU8 = AtomicU8::new(Doing::Opening as u8);

/// Says that the loop is still going, and what it does next.
pub fn note(doing: Doing) {
    DOING.store(doing as u8, Ordering::Relaxed);
    BEATS.fetch_add(1, Ordering::Relaxed);
}

/// Starts keeping notes in `folder`.
pub fn start(title: &str, folder: &Path) {
    let file = folder.join(FILE);
    let game = version().unwrap_or_else(|| format!("{title}, built from source"));

    let (crashes, name) = (file.clone(), game.clone());
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let thread = thread::current();
        let trace = std::backtrace::Backtrace::force_capture();
        let text = format!(
            "crashed while {}, in the thread {}\n{info}\n{trace}",
            doing(),
            thread.name().unwrap_or("without a name"),
        );
        write(&crashes, &name, &text);
        usual(info);
    }));

    let watching = thread::Builder::new()
        .name("watch".into())
        .spawn(move || watch(&file, &game));
    if let Err(error) = watching {
        eprintln!("freezes will not be noted: {error}");
    }
}

fn watch(file: &Path, game: &str) {
    let mut watch = Watch::default();
    loop {
        // A computer that was asleep wakes to one short wait, and not to a long one.
        thread::sleep(Duration::from_secs(1));
        match watch.look(BEATS.load(Ordering::Relaxed)) {
            Some(News::Froze) => {
                let text = format!("froze while {}\n{}", doing(), waiting_for());
                write(file, game, &text);
            }
            Some(News::WentOn { after }) => {
                write(file, game, &format!("went on after {after} seconds"));
            }
            None => {}
        }
    }
}

#[derive(Debug, PartialEq)]
enum News {
    Froze,
    WentOn { after: u32 },
}

/// Tells a freeze from a slow moment, given a look at the count of beats each second.
#[derive(Default)]
struct Watch {
    beats: u64,
    still: u32,
}

impl Watch {
    fn look(&mut self, beats: u64) -> Option<News> {
        if beats != self.beats {
            self.beats = beats;
            let after = std::mem::take(&mut self.still);
            return (after >= FROZEN).then_some(News::WentOn { after });
        }
        self.still = self.still.saturating_add(1);
        (self.still == FROZEN).then_some(News::Froze)
    }
}

fn doing() -> &'static str {
    let now = DOING.load(Ordering::Relaxed);
    ALL.iter()
        .find(|(doing, _)| *doing as u8 == now)
        .map_or("doing something unknown", |(_, words)| words)
}

/// What Linux says that the main thread is waiting for: the system call, and the file or
/// timer it reads, if it reads one.
fn waiting_for() -> String {
    let Ok(call) = fs::read_to_string("/proc/self/syscall") else {
        return "this system does not say what it is waiting for".into();
    };
    let call = call.trim();
    let source = call
        .split_whitespace()
        .nth(1)
        .and_then(|number| u32::from_str_radix(number.trim_start_matches("0x"), 16).ok())
        .and_then(|number| fs::read_link(format!("/proc/self/fd/{number}")).ok());
    match source {
        Some(source) => format!("system call: {call}\nfirst value: {}", source.display()),
        None => format!("system call: {call}"),
    }
}

/// The game and version that its package gives.
fn version() -> Option<String> {
    let file = std::env::current_exe().ok()?.with_file_name("VERSION");
    let text = fs::read_to_string(file).ok()?;
    Some(text.trim().to_owned())
}

fn write(file: &Path, game: &str, text: &str) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    if let Err(error) = append(file, &format!("{} {game} {text}\n\n", date(now))) {
        eprintln!("{} could not be written: {error}", file.display());
    }
}

fn append(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let full = fs::metadata(file).is_ok_and(|about| about.len() > LONGEST_FILE);
    let mut options = fs::OpenOptions::new();
    if full {
        options.write(true).truncate(true);
    } else {
        options.create(true).append(true);
    }
    options.open(file)?.write_all(text.as_bytes())
}

/// The date and time in UTC, from seconds since 1970.
fn date(seconds: u64) -> String {
    let (mut days, time) = (seconds / 86_400, seconds % 86_400);
    let leap =
        |year: u64| year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    let mut year = 1970;
    while days >= 365 + u64::from(leap(year)) {
        days -= 365 + u64::from(leap(year));
        year += 1;
    }
    let february = 28 + u64::from(leap(year));
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!(
        "{year}-{month:02}-{:02} {:02}:{:02}:{:02} UTC",
        days + 1,
        time / 3_600,
        time / 60 % 60,
        time % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_freeze_is_told_once_and_so_is_its_end() {
        let mut watch = Watch::default();
        let news: Vec<_> = [1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 4]
            .into_iter()
            .filter_map(|beats| watch.look(beats))
            .collect();
        assert_eq!(news, [News::Froze, News::WentOn { after: 7 }]);
    }

    #[test]
    fn a_slow_moment_is_not_a_freeze() {
        let mut watch = Watch::default();
        for beats in [1, 1, 1, 1, 1, 2, 2, 2, 2, 3] {
            assert_eq!(watch.look(beats), None);
        }
    }

    #[test]
    fn dates_are_right_at_the_edges_of_months_and_years() {
        for (seconds, expected) in [
            (0, "1970-01-01 00:00:00 UTC"),
            (951_782_399, "2000-02-28 23:59:59 UTC"),
            (951_782_400, "2000-02-29 00:00:00 UTC"),
            (1_798_675_199, "2026-12-30 23:59:59 UTC"),
            (1_798_761_600, "2027-01-01 00:00:00 UTC"),
        ] {
            assert_eq!(date(seconds), expected);
        }
    }

    #[test]
    fn notes_add_up_until_the_file_is_too_long() {
        let folder = std::env::temp_dir().join(format!("blackbox-{}", std::process::id()));
        let file = folder.join("new").join(FILE);
        append(&file, "one ").unwrap();
        append(&file, "two").unwrap();
        let both = fs::read_to_string(&file).unwrap();
        append(&file, &"x".repeat(LONGEST_FILE as usize)).unwrap();
        append(&file, "afresh").unwrap();
        let after = fs::read_to_string(&file).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!((both.as_str(), after.as_str()), ("one two", "afresh"));
    }
}
