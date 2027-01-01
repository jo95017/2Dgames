//! What the player asked for from the Mac package: every game from one Homebrew command. The
//! rules and their numbers are in the issue "Mac package: every game from one Homebrew command".
//!
//! The tests in `on_a_mac` need Apple's tools, so elsewhere they are left out, and are not
//! counted as passing. Nothing here signs as anybody, talks to Apple or GitHub, or installs
//! anything.
//!
//! The scripts that they expect, besides `packaging/mac.sh` and `packaging/cask.sh`:
//!
//! - `packaging/check/mac.sh FOLDER` starts every app in FOLDER, and fails if one does not
//!   draw a picture.
//! - `packaging/mac-sign.sh ZIP FOLDER` signs the package ZIP, has Apple notarise it, and puts
//!   the result in FOLDER under the same name. SIGN_IDENTITY, NOTARY_KEY_FILE, NOTARY_KEY_ID
//!   and NOTARY_ISSUER say as whom.
//! - `packaging/mac-publish.sh ZIP TAP` publishes ZIP on GitHub, downloads it again to check
//!   it, and then lists it in TAP, a clone of the Homebrew tap.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// A folder that is thrown away afterwards, with stand-ins for programs in `bin`.
struct Desk(PathBuf);

impl Desk {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("mac-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        fs::create_dir_all(folder.join("home")).unwrap();
        // The system's own name for the folder, which is what its sandbox goes by.
        Self(folder.canonicalize().unwrap())
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn program(&self, name: &str, script: &str) {
        write_program(&self.path("bin").join(name), script);
    }

    /// `program`, with the stand-ins ahead of the real ones and a home folder of its own.
    fn command(&self, program: impl AsRef<Path>) -> Command {
        let path = std::env::var("PATH").unwrap();
        let mut command = Command::new(program.as_ref());
        command
            .current_dir(&self.0)
            .env("HOME", self.path("home"))
            .env("DESK", &self.0)
            .env("PATH", format!("{}:{path}", self.path("bin").display()));
        command
    }

    fn noted(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap_or_default()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_program(file: &Path, script: &str) {
    fs::write(file, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

fn script(name: &str) -> PathBuf {
    let file = Path::new(ROOT).join("packaging").join(name);
    assert!(file.is_file(), "packaging/{name} is not written yet");
    file
}

fn said(output: &Output) -> String {
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text += &String::from_utf8_lossy(&output.stderr);
    text
}

/// The folder in `packaging/` and the title of every game.
fn games() -> Vec<(String, String)> {
    let mut games = Vec::new();
    for entry in fs::read_dir(Path::new(ROOT).join("packaging")).unwrap() {
        let folder = entry.unwrap().path();
        if let Ok(title) = fs::read_to_string(folder.join("title")) {
            let game = folder.file_name().unwrap().to_str().unwrap();
            games.push((game.to_owned(), title.trim().to_owned()));
        }
    }
    games.sort_unstable();
    assert!(games.len() >= 22, "some games are missing: {games:?}");
    games
}

/// Rules 9 and 10: which of GitHub's workflows a tag starts, and what has to pass first.
mod tags {
    use super::*;

    const PI: &str = "release.yml";

    fn workflows() -> Vec<(String, String)> {
        fs::read_dir(Path::new(ROOT).join(".github/workflows"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .map(|file| {
                let name = file.file_name().unwrap().to_str().unwrap().to_owned();
                (name, fs::read_to_string(&file).unwrap())
            })
            .collect()
    }

    fn indent(line: &str) -> usize {
        line.len() - line.trim_start().len()
    }

    /// The lines under `key`, which is the first line that starts with it, and what follows it
    /// on its own line.
    fn under<'a>(text: &'a str, key: &str) -> Option<(&'a str, String)> {
        let mut lines = text.lines();
        let first = lines.find(|line| line.trim_start().starts_with(key))?;
        let inside: Vec<&str> = lines
            .take_while(|line| {
                let item = indent(line) == indent(first) && line.trim_start().starts_with("- ");
                line.trim().is_empty() || indent(line) > indent(first) || item
            })
            .collect();
        Some((first.trim_start()[key.len()..].trim(), inside.join("\n")))
    }

    /// A list, whether it is written as `[a, b]`, as `a` or with a line for each.
    fn list((beside, below): (&str, String)) -> Vec<String> {
        let items: Vec<&str> = if beside.is_empty() {
            below
                .lines()
                .filter_map(|line| line.trim().strip_prefix("- "))
                .collect()
        } else {
            let inside = beside.strip_prefix('[').and_then(|b| b.strip_suffix(']'));
            inside.unwrap_or(beside).split(',').collect()
        };
        items
            .iter()
            .map(|item| item.trim().trim_matches(['"', '\'']).to_owned())
            .collect()
    }

    /// Whether a tag fits one of GitHub's filter patterns, of which these know `*`, `**`,
    /// `[0-9]`, and `+` and `?` after a letter or a set.
    fn fits(pattern: &[char], tag: &[char]) -> bool {
        let Some(&first) = pattern.first() else {
            return tag.is_empty();
        };
        if first == '*' {
            let deep = pattern.get(1) == Some(&'*');
            let rest = &pattern[1 + usize::from(deep)..];
            return (0..=tag.len())
                .any(|taken| (deep || !tag[..taken].contains(&'/')) && fits(rest, &tag[taken..]));
        }
        assert!(!"!\\".contains(first), "this test does not know {first}");
        let length = if first == '[' {
            pattern.iter().position(|&c| c == ']').unwrap() + 1
        } else {
            1
        };
        let one = |letter: char| {
            if first != '[' {
                return letter == first;
            }
            let set = &pattern[1..length - 1];
            set.contains(&letter)
                || set
                    .windows(3)
                    .any(|range| range[1] == '-' && (range[0]..=range[2]).contains(&letter))
        };
        let (least, most, rest) = match pattern.get(length) {
            Some('+') => (1, tag.len(), &pattern[length + 1..]),
            Some('?') => (0, 1, &pattern[length + 1..]),
            _ => (1, 1, &pattern[length..]),
        };
        (least..=most.min(tag.len()))
            .any(|taken| tag[..taken].iter().all(|&c| one(c)) && fits(rest, &tag[taken..]))
    }

    /// The names of the workflows that start when `tag` is pushed.
    fn started_by(tag: &str) -> Vec<String> {
        let tag: Vec<char> = tag.chars().collect();
        let starts = |text: &str| {
            let Some((_, push)) = under(text, "push:") else {
                return false;
            };
            match under(&push, "tags:") {
                Some(tags) => list(tags).iter().any(|pattern| {
                    let pattern: Vec<char> = pattern.chars().collect();
                    fits(&pattern, &tag)
                }),
                // A push filtered by branch alone leaves tags out.
                None => under(&push, "branches:").is_none(),
            }
        };
        let mut started: Vec<String> = workflows()
            .into_iter()
            .filter(|(_, text)| starts(text))
            .map(|(name, _)| name)
            .collect();
        started.sort_unstable();
        started
    }

    #[test]
    fn this_test_reads_patterns_as_github_does() {
        for (pattern, tag, expected) in [
            ("*-v[0-9]*", "clean-plate-v0.1.3", true),
            ("*-v[0-9]*", "mac-1.0.0", false),
            ("mac-[0-9]+.[0-9]+.[0-9]+", "mac-1.10.0", true),
            ("mac-[0-9]+.[0-9]+.[0-9]+", "mac-1.10", false),
            ("mac-*", "mac-1/2", false),
            ("mac-**", "mac-1/2", true),
            ("v1?", "v", true),
        ] {
            let letters = |text: &str| text.chars().collect::<Vec<_>>();
            let fit = fits(&letters(pattern), &letters(tag));
            assert_eq!(fit, expected, "{pattern} and {tag}");
        }
        let lines = "on:\n  push:\n    tags:\n      - 'a'\n      - \"b\"\n  other:\n";
        let (_, push) = under(lines, "push:").unwrap();
        assert_eq!(list(under(&push, "tags:").unwrap()), ["a", "b"]);
    }

    #[test]
    fn a_mac_tag_does_not_start_the_raspberry_pi_release() {
        for tag in ["mac-1.0.0", "mac-1.0.10", "mac-20.3.0"] {
            assert!(!started_by(tag).contains(&PI.to_owned()), "{tag}");
        }
    }

    #[test]
    fn a_mac_tag_starts_one_release_of_its_own() {
        for tag in ["mac-1.0.0", "mac-1.0.10", "mac-20.3.0"] {
            let started = started_by(tag);
            assert_eq!(started.len(), 1, "{tag} starts {started:?}");
        }
    }

    #[test]
    fn a_games_tag_starts_only_the_raspberry_pi_release() {
        for (game, _) in games() {
            let tag = format!("{game}-v0.1.10");
            assert_eq!(started_by(&tag), [PI], "{tag}");
        }
    }

    /// The scripts are tested below. This is the order that GitHub runs them in, which cannot
    /// be tried here.
    #[test]
    fn publishing_waits_for_every_other_step() {
        let started = started_by("mac-1.0.0");
        let text = workflows()
            .into_iter()
            .find(|(name, _)| started.contains(name) && name != PI)
            .map(|(_, text)| text)
            .expect("there is no release for the Mac yet");
        assert!(!text.contains("continue-on-error"), "a failure is ignored");

        let (_, jobs) = under(&text, "jobs:").unwrap();
        let jobs: Vec<(String, String)> = jobs
            .lines()
            .filter(|line| indent(line) == 2 && !line.trim_start().starts_with('#'))
            .map(|line| line.trim().trim_end_matches(':').to_owned())
            .map(|name| {
                let (_, steps) = under(&jobs, &format!("{name}:")).unwrap();
                (name, steps)
            })
            .collect();
        let steps = |name: &str| &jobs.iter().find(|(job, _)| job == name).unwrap().1;

        // The job that publishes, then those it waits for, then those that they wait for.
        let publishes = |(_, steps): &&(String, String)| steps.contains("mac-publish.sh");
        let (last, _) = jobs.iter().find(publishes).expect("nothing publishes");
        let mut before = vec![last.clone()];
        let mut next = 0;
        while let Some(job) = before.get(next).cloned() {
            let steps = steps(&job);
            // A job's own condition, and not that of a step inside it.
            let condition = steps.lines().find(|line| line.starts_with("    if:"));
            for careless in ["always()", "failure()", "cancelled()"] {
                let runs = condition.is_some_and(|condition| condition.contains(careless));
                assert!(!runs, "{job} runs even after something has failed");
            }
            for needed in under(steps, "needs:").map(list).unwrap_or_default() {
                if !before.contains(&needed) {
                    before.push(needed);
                }
            }
            next += 1;
        }

        let runs = |line: &str, step| match step {
            "the tests" => line.contains("cargo test") || line.contains("cargo nextest run"),
            _ => line.contains(step),
        };
        for step in [
            "the tests",
            "packaging/mac.sh",
            "packaging/check/mac.sh",
            "packaging/mac-sign.sh",
        ] {
            let waited_for = before.iter().any(|job| {
                steps(job)
                    .lines()
                    .any(|line| !line.trim_start().starts_with('#') && runs(line, step))
            });
            assert!(waited_for, "publishing does not wait for {step}");
        }
    }

    #[test]
    fn the_raspberry_pi_installer_takes_no_notice_of_mac_tags() {
        let desk = Desk::new("installer");
        desk.program("uname", "[ \"$1\" = -s ] && echo Linux || echo aarch64");
        desk.program("id", "echo 1000");
        desk.program("sudo", "exit 0");
        desk.program("xdg-user-dir", "echo \"$HOME/Desktop\"");
        // Serves the tags, and says of every package that it is not there.
        desk.program(
            "wget",
            r#"for last; do :; done
while [ "$1" != -O ]; do shift; done
case "$last" in
  */info/refs*) cp "$DESK/tags" "$2" ;;
  *-pi5.tar.gz) basename "$last" >> "$DESK/asked"; exit 8 ;;
  *) echo picture > "$2" ;;
esac"#,
        );
        let install = || {
            let output = desk.command(script("install-all.sh")).output().unwrap();
            assert!(output.status.success(), "{}", said(&output));
        };

        let mac = "0123 refs/tags/mac-1.0.0\n0123 refs/tags/mac-2.0.0\n";
        fs::write(desk.path("tags"), mac).unwrap();
        install();
        assert_eq!(desk.noted("asked"), "");

        let both = format!("{mac}0123 refs/tags/gem-drop-v0.1.3\n");
        fs::write(desk.path("tags"), both).unwrap();
        install();
        assert_eq!(desk.noted("asked"), "gem-drop-pi5.tar.gz\n");
    }
}

#[cfg(target_os = "macos")]
mod on_a_mac {
    use std::collections::HashSet;
    use std::os::unix::fs::symlink;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    use retro2d::shared::icon;

    use super::*;

    const ZIP: &str = "2d-games-1.0.0-mac.zip";
    const FOLDER: &str = "2D Games";

    /// Longer than any game takes to start, even on a busy Mac.
    const PATIENCE: Duration = Duration::from_secs(60);

    fn must(command: &mut Command) -> String {
        let output = command.output().unwrap();
        assert!(output.status.success(), "{command:?}: {}", said(&output));
        String::from_utf8(output.stdout).unwrap()
    }

    fn unzip(zip: &Path, folder: &Path) {
        must(
            Command::new("/usr/bin/ditto")
                .args(["-x", "-k"])
                .args([zip, folder]),
        );
    }

    fn zip(folder: &Path, zip: &Path) {
        must(
            Command::new("/usr/bin/ditto")
                .args(["-c", "-k", "--keepParent"])
                .args([folder, zip]),
        );
    }

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name != ".DS_Store")
            .collect();
        names.sort_unstable();
        names
    }

    fn titles() -> Vec<String> {
        let mut titles: Vec<String> = games()
            .into_iter()
            .map(|(_, title)| format!("{title}.app"))
            .collect();
        titles.sort_unstable();
        titles
    }

    /// What an app says about itself.
    fn about(app: &Path, key: &str) -> String {
        let plist = app.join("Contents/Info.plist");
        must(
            Command::new("plutil")
                .args(["-extract", key, "raw"])
                .arg(plist),
        )
        .trim()
        .to_owned()
    }

    /// The package made from the games as built for these tests, in a copy of the project.
    fn package(desk: &Desk, without: Option<&str>) -> Output {
        let work = desk.path("work");
        fs::create_dir_all(work.join("target/release")).unwrap();
        for name in names(Path::new(ROOT)) {
            if !["packaging", "package", "target"].contains(&name.as_str()) {
                symlink(Path::new(ROOT).join(&name), work.join(&name)).unwrap();
            }
        }
        must(
            Command::new("cp")
                .arg("-R")
                .arg(Path::new(ROOT).join("packaging"))
                .arg(&work),
        );
        let built = Path::new(env!("CARGO_BIN_EXE_clean-plate"))
            .parent()
            .unwrap();
        for (game, _) in games() {
            if Some(game.as_str()) != without {
                let program = work.join("target/release").join(&game);
                symlink(built.join(&game), program).unwrap();
            }
        }
        desk.command(work.join("packaging/mac.sh"))
            .arg("1.0.0")
            .output()
            .unwrap()
    }

    /// Every game's folder in `packaging/` and its app, unpacked from a whole package.
    fn apps(desk: &Desk) -> Vec<(String, PathBuf)> {
        let output = package(desk, None);
        assert!(output.status.success(), "{}", said(&output));
        unzip(&desk.path("work/package").join(ZIP), &desk.path("out"));
        games()
            .into_iter()
            .map(|(game, title)| {
                let app = desk.path("out").join(FOLDER).join(format!("{title}.app"));
                (game, app)
            })
            .collect()
    }

    /// Runs an app's program with a rule of the system's sandbox, and returns what it said.
    fn run(desk: &Desk, app: &Path, rule: &str, words: &[&str]) -> String {
        let program = app
            .join("Contents/MacOS")
            .join(about(app, "CFBundleExecutable"));
        let log = desk.path("log");
        let file = fs::File::create(&log).unwrap();
        let mut game = desk
            .command("/usr/bin/sandbox-exec")
            .args(["-p", &format!("(version 1)(allow default){rule}")])
            .arg(program)
            .args(words)
            .stdout(Stdio::null())
            .stderr(file)
            .spawn()
            .unwrap();
        let started = Instant::now();
        while game.try_wait().unwrap().is_none() {
            if started.elapsed() > PATIENCE {
                game.kill().unwrap();
                game.wait().unwrap();
                panic!("{} did not finish", app.display());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        fs::read_to_string(log).unwrap()
    }

    /// Rules 1, 2, 3, 7 and 8.
    #[test]
    fn the_package_is_one_folder_with_a_complete_app_for_every_game() {
        let desk = Desk::new("package");
        let apps = apps(&desk);
        assert_eq!(names(&desk.path("out")), [FOLDER]);
        assert_eq!(names(&desk.path("out").join(FOLDER)), titles());

        let mut identifiers = HashSet::new();
        for (game, app) in &apps {
            let packaging = Path::new(ROOT).join("packaging").join(game);
            let resources = app.join("Contents/Resources");

            let title = fs::read_to_string(packaging.join("title")).unwrap();
            assert_eq!(about(app, "CFBundleName"), title.trim());
            assert_eq!(about(app, "CFBundleShortVersionString"), "1.0.0", "{game}");
            assert!(identifiers.insert(about(app, "CFBundleIdentifier")));

            // The picture in the app's icon is the game's own.
            let set = desk.path(&format!("{game}.iconset"));
            let named = resources.join(about(app, "CFBundleIconFile"));
            let icns = named.with_extension("icns");
            must(
                Command::new("iconutil")
                    .args(["--convert", "iconset", "--output"])
                    .args([&set, &icns]),
            );
            let picture = |file| icon::from_png(&fs::read(file).unwrap()).unwrap().big;
            assert!(
                picture(set.join("icon_256x256.png"))
                    == picture(packaging.join(format!("{game}.png"))),
                "{game} has another icon"
            );

            assert_eq!(names(&resources.join("assets")), [game.as_str()]);
            must(
                Command::new("diff")
                    .arg("-r")
                    .arg(Path::new(ROOT).join("assets").join(game))
                    .arg(resources.join("assets").join(game)),
            );

            let licence = fs::read(Path::new(ROOT).join("LICENSE")).unwrap();
            assert!(
                fs::read(resources.join("LICENSE")).unwrap() == licence,
                "{game}"
            );
            let libraries = fs::read_to_string(resources.join("LIBRARIES.txt")).unwrap();
            for library in ["\nmacroquad ", "\nkira ", "\nobjc2-core-audio "] {
                assert!(
                    libraries.contains(library),
                    "{game}: nothing about {library:?}"
                );
            }

            must(
                Command::new("codesign")
                    .args(["--verify", "--deep", "--strict"])
                    .arg(app),
            );
        }
    }

    /// Rule 3, and the start in rule 10. The games cannot read the sounds in the project, and
    /// stop before the first note is heard. No window is seen.
    #[test]
    fn every_game_starts_from_its_app_and_loads_its_own_sounds() {
        let desk = Desk::new("starts");
        let apps = apps(&desk);
        let rule = format!("(deny file-read* (subpath \"{ROOT}/assets\"))");
        let start = |game: &str, app: &Path| {
            let picture = desk.path(&format!("{game}.png"));
            let words = ["--screen", "title", "--at", "0", "--capture"];
            let words = [&words[..], &[picture.to_str().unwrap()]].concat();
            let said = run(&desk, app, &rule, &words);
            assert!(picture.is_file(), "{game} did not start: {said}");
            assert!(
                !said.contains("no sound:"),
                "this Mac plays no sound, so this cannot be checked here: {said}"
            );
            said
        };
        for (game, app) in &apps {
            let said = start(game, app);
            assert!(!said.contains("no sounds in"), "{game}: {said}");
            assert!(!said.contains(".ogg"), "{game}: {said}");
        }

        // A game without its sounds does say so, or the check above would mean nothing.
        let (game, app) = &apps[0];
        fs::remove_dir_all(app.join("Contents/Resources/assets")).unwrap();
        assert!(start(game, app).contains("no sounds in"));
    }

    /// Rule 7. With nowhere to open a window, a game crashes before one is seen.
    #[test]
    fn every_games_crash_note_gives_the_collections_version() {
        let desk = Desk::new("crash");
        for (game, app) in apps(&desk) {
            let rule = "(deny mach-lookup (global-name-regex #\"windowserver\"))";
            run(&desk, &app, rule, &[]);
            let note = format!("home/Library/Application Support/{game}/problems.txt");
            let note = desk.noted(&note);
            let first = note.lines().next().unwrap_or_default();
            let words: Vec<&str> = first.split_whitespace().collect();
            assert!(first.contains(" crashed while "), "{game}: {note}");
            assert!(words.contains(&"1.0.0"), "{game}: {first}");
        }
    }

    /// Rule 10.
    #[test]
    fn a_game_that_is_not_built_stops_the_package() {
        let desk = Desk::new("missing");
        let output = package(&desk, Some("river-hop"));
        assert!(!output.status.success());
        assert!(said(&output).contains("river-hop"), "{}", said(&output));
        assert!(!desk.path("work/package").join(ZIP).exists());
    }

    /// Stands in for Homebrew: writes down each thing that a cask says, as `zap.trash<tab>...`.
    const READER: &str = r##"
class Reader
  def initialize(prefix); @prefix = prefix; @known = {}; end
  def note(key, value)
    case value
    when Hash then value.each { |k, v| note("#{key}.#{k}", v) }
    when Array then value.each { |v| note(key, v) }
    else puts "#{@prefix}#{key}\t#{value}"
    end
  end
  def method_missing(key, *values, **named, &block)
    return @known[key] if values.empty? && named.empty? && block.nil?
    @known[key] = values.first
    values.each { |value| note(key, value) }
    note(key, named)
    Reader.new("#{@prefix}#{key}.").instance_eval(&block) if block
  end
  def respond_to_missing?(*) true end
end
def cask(name, &block)
  puts "cask\t#{name}"
  Reader.new("").instance_eval(&block)
end
load ARGV[0]
"##;

    /// What a cask says, as pairs.
    fn read_cask(file: &Path) -> Vec<(String, String)> {
        must(Command::new("/usr/bin/ruby").args(["-e", READER]).arg(file))
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect()
    }

    fn all<'a>(cask: &'a [(String, String)], key: &str) -> Vec<&'a str> {
        cask.iter()
            .filter(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
            .collect()
    }

    fn checksum(file: &Path) -> String {
        let line = must(Command::new("shasum").args(["-a", "256"]).arg(file));
        line.split_whitespace().next().unwrap().to_owned()
    }

    /// The cask for a package, and the package's checksum.
    fn cask(desk: &Desk) -> (Vec<(String, String)>, String) {
        let zip = desk.path(ZIP);
        fs::write(&zip, "a package").unwrap();
        let text = must(desk.command(script("cask.sh")).arg(&zip));
        fs::write(desk.path("cask.rb"), text).unwrap();
        (read_cask(&desk.path("cask.rb")), checksum(&zip))
    }

    /// Rules 1, 4, 6, 7 and 11. All of the games are one thing to Homebrew, so they come and
    /// go together.
    #[test]
    fn homebrew_is_told_of_one_folder_for_apple_silicon() {
        let desk = Desk::new("cask");
        let (cask, checksum) = cask(&desk);
        assert_eq!(all(&cask, "cask"), ["2d-games"]);
        assert_eq!(all(&cask, "version"), ["1.0.0"]);
        assert_eq!(all(&cask, "sha256"), [checksum]);
        let link = format!("https://github.com/jo95017/2Dgames/releases/download/mac-1.0.0/{ZIP}");
        assert_eq!(all(&cask, "url"), [link]);
        assert_eq!(all(&cask, "depends_on.arch"), ["arm64"]);

        assert_eq!(all(&cask, "suite"), [FOLDER]);
        for other in ["app", "pkg", "installer", "binary", "artifact"] {
            assert!(all(&cask, other).is_empty(), "it also installs {other}");
        }
    }

    /// Rule 5.
    #[test]
    fn high_scores_go_only_when_homebrew_is_asked_to_zap_them() {
        let desk = Desk::new("zap");
        let (cask, _) = cask(&desk);
        let mut scores: Vec<String> = games()
            .iter()
            .map(|(game, _)| format!("~/Library/Application Support/{game}"))
            .collect();
        scores.sort_unstable();
        let mut zapped = all(&cask, "zap.trash");
        zapped.sort_unstable();
        assert_eq!(zapped, scores);

        for (key, value) in &cask {
            let elsewhere = key.starts_with("zap.") || !value.contains("Library");
            assert!(elsewhere, "{key} touches {value}");
        }
    }

    /// Makes a folder of pretend apps, one for every game except `without`. Each runs
    /// `program`, which is given the words that the game would be.
    fn pretend(desk: &Desk, without: Option<&str>, program: &str) -> PathBuf {
        let folder = desk.path(FOLDER);
        for (game, title) in games() {
            if Some(game.as_str()) == without {
                continue;
            }
            let contents = folder.join(format!("{title}.app/Contents"));
            fs::create_dir_all(contents.join("MacOS")).unwrap();
            fs::create_dir_all(contents.join("Resources")).unwrap();
            write_program(&contents.join("MacOS").join(&game), program);
            let keys = [
                ("CFBundleExecutable", game.clone()),
                ("CFBundleIdentifier", format!("io.github.jo95017.{game}")),
                ("CFBundleName", title),
                ("CFBundlePackageType", "APPL".to_owned()),
                ("CFBundleShortVersionString", "1.0.0".to_owned()),
                ("CFBundleVersion", "1.0.0".to_owned()),
            ];
            let keys: String = keys
                .iter()
                .map(|(key, value)| format!("<key>{key}</key><string>{value}</string>"))
                .collect();
            let plist = format!("<plist version=\"1.0\"><dict>{keys}</dict></plist>");
            fs::write(contents.join("Info.plist"), plist).unwrap();
        }
        folder
    }

    /// What a game does when asked for pictures: one is saved under the name given, and
    /// several have the time added, such as shot-5.png.
    const DRAWS: &str = r#"file= times=2
while [ $# -gt 0 ]; do
  case "$1" in --capture) file="$2" ;; --at) times="$2" ;; esac
  shift
done
[ -n "$file" ] || exit 0
case "$times" in
  *,*) for time in $(echo "$times" | tr , ' '); do cp "$DESK/picture.png" "${file%.png}-$time.png"; done ;;
  *) cp "$DESK/picture.png" "$file" ;;
esac"#;

    /// Rule 10.
    #[test]
    fn the_check_before_a_release_finds_a_game_that_does_not_start() {
        let check = |name: &str, broken: &str| {
            let desk = Desk::new(name);
            let picture = Path::new(ROOT).join("packaging/gem-drop/gem-drop.png");
            fs::copy(picture, desk.path("picture.png")).unwrap();
            let folder = pretend(&desk, None, DRAWS);
            if !broken.is_empty() {
                let program = folder.join("River Hop.app/Contents/MacOS/river-hop");
                write_program(&program, broken);
            }
            desk.command(script("check/mac.sh"))
                .arg(folder)
                .output()
                .unwrap()
        };
        let good = check("check-good", "");
        assert!(good.status.success(), "{}", said(&good));
        for (name, broken) in [
            ("check-crash", "exit 101"),
            ("check-blank", "exit 0"),
            ("check-late-crash", &format!("({DRAWS}\n)\nexit 101")),
        ] {
            let bad = check(name, broken);
            assert!(!bad.status.success(), "{name}: {}", said(&bad));
        }
    }

    /// A desk with stand-ins for Apple's signing tools, and a package with every game except
    /// `without`. Nothing here holds a certificate or a key.
    fn signing(name: &str, without: Option<&str>) -> Desk {
        let desk = Desk::new(name);
        let folder = pretend(&desk, without, "exit 0");
        zip(&folder, &desk.path(ZIP));
        fs::write(desk.path("key.p8"), "not a key").unwrap();
        fs::write(desk.path("status"), "Accepted").unwrap();
        // Signing an app again takes away the ticket that Apple gave it.
        desk.program(
            "codesign",
            r#"for app; do :; done
case " $* " in
  *" --sign "* | *" -s "*) echo "$*" >> "$DESK/signed"; rm -f "$app/Contents/CodeResources" ;;
esac"#,
        );
        // Apple's tool says that it worked even when the answer is no.
        desk.program(
            "xcrun",
            r#"for app; do :; done
case "$1 $2" in
  "notarytool submit")
    unzip -l "$3" >> "$DESK/sent"
    status="$(cat "$DESK/status")"
    case " $* " in
      *json*) printf '{"id":"1","status":"%s","message":"Done"}\n' "$status" ;;
      *) printf '  id: 1\n  status: %s\n' "$status" ;;
    esac ;;
  "notarytool log") echo '{"issues":[]}' ;;
  "stapler staple")
    [ "$(cat "$DESK/status")" = Accepted ] || exit 65
    echo ticket > "$app/Contents/CodeResources" ;;
  "stapler validate") [ -e "$app/Contents/CodeResources" ] ;;
  *) echo "nothing stands in for xcrun $*" >&2; exit 1 ;;
esac"#,
        );
        desk.program(
            "spctl",
            r#"for app; do :; done
case "$app" in *"$(cat "$DESK/distrusted" 2>/dev/null || echo nothing)"*) exit 3 ;; esac
[ -e "$app/Contents/CodeResources" ]"#,
        );
        desk
    }

    fn sign(desk: &Desk) -> Output {
        desk.command(script("mac-sign.sh"))
            .arg(desk.path(ZIP))
            .arg(desk.path("signed-package"))
            .env("SIGN_IDENTITY", "PRETEND-IDENTITY")
            .env("NOTARY_KEY_FILE", desk.path("key.p8"))
            .env("NOTARY_KEY_ID", "PRETEND-KEY")
            .env("NOTARY_ISSUER", "PRETEND-ISSUER")
            .output()
            .unwrap()
    }

    /// Rules 2 and 10. Apple asks for the hardened runtime and a time stamp.
    #[test]
    fn every_app_is_signed_and_carries_apples_approval() {
        let desk = signing("sign", None);
        let output = sign(&desk);
        assert!(output.status.success(), "{}", said(&output));

        let signed = desk.noted("signed");
        let sent = desk.noted("sent");
        unzip(&desk.path("signed-package").join(ZIP), &desk.path("out"));
        let folder = desk.path("out").join(FOLDER);
        assert_eq!(names(&folder), titles());
        for app in titles() {
            let line = signed
                .lines()
                .find(|line| line.ends_with(&format!("/{app}")))
                .unwrap_or_else(|| panic!("{app} was not signed: {signed}"));
            for word in ["PRETEND-IDENTITY", "runtime", "--timestamp"] {
                assert!(line.contains(word), "{app} without {word}: {line}");
            }
            assert!(
                sent.contains(&format!("/{app}/")),
                "{app} did not go to Apple"
            );
            let ticket = folder.join(&app).join("Contents/CodeResources");
            assert!(ticket.is_file(), "{app} has no ticket");
        }
    }

    /// Rule 10.
    #[test]
    fn a_package_that_is_not_complete_or_not_approved_goes_no_further() {
        let refused = |desk: &Desk, why: &str| {
            let output = sign(desk);
            assert!(!output.status.success(), "{why}: {}", said(&output));
            assert!(!desk.path("signed-package").join(ZIP).exists(), "{why}");
        };
        refused(&signing("sign-missing", Some("river-hop")), "a game short");

        let desk = signing("sign-refused", None);
        fs::write(desk.path("status"), "Invalid").unwrap();
        refused(&desk, "refused by Apple");

        let desk = signing("sign-distrusted", None);
        fs::write(desk.path("distrusted"), "River Hop").unwrap();
        refused(&desk, "one app that the Mac would warn about");
    }

    /// A desk with a package, a tap that already lists another app, and a stand-in for GitHub.
    /// It keeps what is released in `github/`, and serves it once it is published.
    fn publishing(name: &str) -> Desk {
        let desk = Desk::new(name);
        zip(&pretend(&desk, None, "exit 0"), &desk.path(ZIP));
        desk.program(
            "gh",
            r#"echo "$*" >> "$DESK/asked"
fetch() {
  [ -e "$DESK/github/$1/published" ] || { echo "release not found" >&2; exit 1; }
  cp "$DESK/github/$1/"*.zip "$2"
  [ ! -e "$DESK/damaged" ] || echo damage >> "$2"
}
what="$1 $2" tag="$3"
case "$what" in
  "release create")
    [ ! -e "$DESK/broken" ] || { echo "GitHub is not answering" >&2; exit 1; }
    mkdir -p "$DESK/github/$tag"
    for word; do case "$word" in *.zip) cp "$word" "$DESK/github/$tag/" ;; esac; done
    case " $* " in *" --draft "* | *" -d "*) ;; *) touch "$DESK/github/$tag/published" ;; esac ;;
  "release edit")
    case " $* " in *" --draft=false "*) touch "$DESK/github/$tag/published" ;; esac ;;
  "release download")
    to="$(basename "$DESK/github/$tag/"*.zip)"
    while [ $# -gt 0 ]; do
      case "$1" in
        --dir | -D) mkdir -p "$2"; to="$2/$to" ;;
        --output | -O) to="$2" ;;
      esac
      shift
    done
    fetch "$tag" "$to" ;;
  *) echo "nothing stands in for gh $what" >&2; exit 1 ;;
esac"#,
        );
        let tap = desk.path("tap");
        git(&desk, &["init", "--quiet", "--bare", "tap.git"]);
        git(&desk, &["clone", "--quiet", "tap.git", "tap"]);
        fs::create_dir(tap.join("Casks")).unwrap();
        fs::write(tap.join("Casks/other.rb"), "cask \"other\"\n").unwrap();
        git(&desk, &["-C", "tap", "checkout", "--quiet", "-b", "main"]);
        git(&desk, &["-C", "tap", "add", "--all"]);
        git(&desk, &["-C", "tap", "commit", "--quiet", "-m", "First"]);
        let push = ["-C", "tap", "push", "--quiet", "-u", "origin", "main"];
        git(&desk, &push);
        desk
    }

    /// Git with nobody's settings.
    fn as_nobody(command: &mut Command) -> &mut Command {
        command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
    }

    fn git(desk: &Desk, words: &[&str]) -> String {
        must(as_nobody(&mut desk.command("git")).args(words))
    }

    fn publish(desk: &Desk, zip: &str) -> Output {
        as_nobody(&mut desk.command(script("mac-publish.sh")))
            .args([desk.path(zip), desk.path("tap")])
            .env("GH_REPO", "jo95017/2Dgames")
            .env("GH_TOKEN", "pretend")
            .output()
            .unwrap()
    }

    /// The listing that everyone gets from the tap.
    fn listing(desk: &Desk) -> Vec<(String, String)> {
        let text = git(
            desk,
            &["--git-dir", "tap.git", "show", "main:Casks/2d-games.rb"],
        );
        fs::write(desk.path("listing.rb"), text).unwrap();
        read_cask(&desk.path("listing.rb"))
    }

    /// Rules 9 and 11.
    #[test]
    fn a_release_is_published_and_then_listed() {
        let desk = publishing("publish");
        let next = "2d-games-1.0.1-mac.zip";
        fs::create_dir(desk.path(FOLDER).join("Newer")).unwrap();
        zip(&desk.path(FOLDER), &desk.path(next));

        for (version, file) in [("1.0.0", ZIP), ("1.0.1", next)] {
            let output = publish(&desk, file);
            assert!(output.status.success(), "{}", said(&output));
            let released = desk.path(&format!("github/mac-{version}"));
            assert!(released.join("published").exists());
            let listing = listing(&desk);
            assert_eq!(all(&listing, "version"), [version]);
            assert_eq!(
                all(&listing, "sha256"),
                [checksum(&released.join(file)).as_str()]
            );
        }
        let files = ["--git-dir", "tap.git", "ls-tree", "--name-only", "-r"];
        let files = git(&desk, &[&files[..], &["main"]].concat());
        assert_eq!(files, "Casks/2d-games.rb\nCasks/other.rb\n");

        // Nobody else's release is touched, and the Raspberry Pi keeps the "latest" one.
        for line in desk.noted("asked").lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            assert!(words[2].starts_with("mac-1.0."), "{line}");
            let draft = words.contains(&"--draft") || words.contains(&"-d");
            let publishes = words[1] == "create" && !draft
                || words[1] == "edit" && line.contains("draft=false");
            if publishes {
                assert!(words.contains(&"--latest=false"), "{line}");
            }
            assert!(!words.contains(&"--latest"), "{line}");
            assert!(!words.contains(&"--latest=true"), "{line}");
        }
    }

    /// Rule 11.
    #[test]
    fn a_release_that_is_missing_or_damaged_is_not_listed() {
        for trouble in ["broken", "damaged"] {
            let desk = publishing(trouble);
            fs::write(desk.path(trouble), "").unwrap();
            let before = git(&desk, &["--git-dir", "tap.git", "rev-parse", "main"]);
            let output = publish(&desk, ZIP);
            assert!(!output.status.success(), "{trouble}: {}", said(&output));
            let after = git(&desk, &["--git-dir", "tap.git", "rev-parse", "main"]);
            assert_eq!(before, after, "{trouble}");
        }
    }
}
