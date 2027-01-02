//! The script that publishes games, run in a small repository with a stand-in for GitHub
//! and for cargo.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/release.sh");

/// What cargo is asked for, whether one game is released or three.
const CHECKS: &str = "nextest --version\nfmt --check\nclippy --locked\nnextest run\n";

/// A folder with a repository in `work`, whose origin is `github`. It has four games, of which
/// only Clean Plate is out, at v0.1.9.
struct Desk(PathBuf);

impl Desk {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("release-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        fs::create_dir_all(folder.join("work/packaging")).unwrap();
        let desk = Self(folder);

        // Writes down what it was asked, and fails at what `broken` names.
        let cargo = desk.0.join("bin/cargo");
        let script =
            "#!/bin/sh\necho \"$1 $2\" >> ../asked\n[ \"$1 $2\" != \"$(cat ../broken)\" ]\n";
        fs::write(&cargo, script).unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        desk.break_check("nothing");

        fs::copy(SCRIPT, desk.work().join("packaging/release.sh")).unwrap();
        for game in ["clean-plate", "gem-drop", "moon-guard", "river-hop"] {
            let folder = desk.work().join("packaging").join(game);
            fs::create_dir(&folder).unwrap();
            fs::write(folder.join("title"), game).unwrap();
        }
        desk.git(&["init", "--quiet", "--bare", "../github"]);
        desk.git(&["init", "--quiet", "--initial-branch=main"]);
        desk.git(&["remote", "add", "origin", "../github"]);
        desk.commit("First");
        desk.git(&["tag", "clean-plate-v0.1.9"]);
        desk.git(&["push", "--quiet", "origin", "main", "clean-plate-v0.1.9"]);
        desk
    }

    fn work(&self) -> PathBuf {
        self.0.join("work")
    }

    /// A command in the repository that knows nothing of this computer's own git settings.
    fn command(&self, program: impl AsRef<Path>) -> Command {
        let path = std::env::var("PATH").unwrap();
        let mut command = Command::new(program.as_ref());
        command
            .current_dir(self.work())
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE");
        command
    }

    fn git(&self, words: &[&str]) -> String {
        let output = self.command("git").args(words).output().unwrap();
        assert!(output.status.success(), "git {words:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    fn commit(&self, message: &str) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "--message", message]);
    }

    fn break_check(&self, check: &str) {
        fs::write(self.0.join("broken"), check).unwrap();
    }

    fn release(&self, words: &[&str]) -> Output {
        let script = self.work().join("packaging/release.sh");
        self.command(script).args(words).output().unwrap()
    }

    /// Tags on the stand-in for GitHub.
    fn published(&self) -> String {
        self.git(&["ls-remote", "--tags", "origin"])
    }

    /// Asks for a release that must be refused for `reason`, leaving no tag anywhere.
    fn refuses(&self, words: &[&str], reason: &str) {
        let before = (self.published(), self.git(&["tag"]));
        let output = self.release(words);
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{words:?} went ahead");
        assert!(said.contains(reason), "{words:?}: {said}");
        assert_eq!(before, (self.published(), self.git(&["tag"])), "{words:?}");
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_pushed_and_passing_commit_is_released() {
    let desk = Desk::new("good");
    desk.commit("Second");
    desk.git(&["push", "--quiet", "origin", "main"]);

    let output = desk.release(&["clean-plate", "0.1.10"]);
    assert!(output.status.success(), "{output:?}");

    let head = desk.git(&["rev-parse", "HEAD"]);
    let line = format!("{}\trefs/tags/clean-plate-v0.1.10", head.trim());
    assert!(desk.published().contains(&line), "{}", desk.published());
    let asked = fs::read_to_string(desk.0.join("asked")).unwrap();
    assert_eq!(asked, CHECKS);
}

#[test]
fn three_games_are_released_after_one_round_of_checks() {
    let desk = Desk::new("three");
    let words = [
        "clean-plate",
        "0.2.0",
        "gem-drop",
        "0.1.0",
        "river-hop",
        "1.0.0",
    ];
    let output = desk.release(&words);
    assert!(output.status.success(), "{output:?}");

    let published = desk.published();
    for tag in ["clean-plate-v0.2.0", "gem-drop-v0.1.0", "river-hop-v1.0.0"] {
        assert!(
            published.contains(&format!("refs/tags/{tag}\n")),
            "{published}"
        );
    }
    let asked = fs::read_to_string(desk.0.join("asked")).unwrap();
    assert_eq!(asked, CHECKS);
}

#[test]
fn the_mac_package_is_released_by_the_name_mac() {
    let desk = Desk::new("mac");
    let output = desk.release(&["mac", "1.0.0"]);
    assert!(output.status.success(), "{output:?}");
    assert!(desk.published().contains("refs/tags/mac-1.0.0\n"));
    let asked = fs::read_to_string(desk.0.join("asked")).unwrap();
    assert_eq!(asked, CHECKS);

    desk.refuses(&["mac", "1.0.0"], "mac-1.0.0 is already out");
    desk.refuses(&["mac", "0.9.0"], "mac-1.0.0 is already out");
    desk.refuses(&["mac", "1.0"], "is not a version");

    let output = desk.release(&["mac", "1.0.10", "clean-plate", "0.2.0"]);
    assert!(output.status.success(), "{output:?}");
    let published = desk.published();
    for tag in ["mac-1.0.10", "clean-plate-v0.2.0"] {
        let tag = format!("refs/tags/{tag}\n");
        assert!(published.contains(&tag), "{published}");
    }
    desk.refuses(&["mac", "1.0.9"], "mac-1.0.10 is already out");
}

#[test]
fn one_wrong_game_stops_them_all() {
    let desk = Desk::new("several");
    desk.refuses(
        &["gem-drop", "0.1.0", "river-hop"],
        "give a game and a version",
    );
    desk.refuses(
        &["gem-drop", "0.1.0", "soup-bowl", "0.1.0"],
        "no game called soup-bowl",
    );
    desk.refuses(
        &["gem-drop", "0.1.0", "clean-plate", "0.1.9"],
        "already out",
    );
    desk.refuses(
        &["gem-drop", "0.1.0", "gem-drop", "0.2.0"],
        "gem-drop is named twice",
    );
    desk.refuses(
        &[
            "clean-plate",
            "0.2.0",
            "gem-drop",
            "0.1.0",
            "moon-guard",
            "0.1.0",
            "river-hop",
            "0.1.0",
        ],
        "at most three",
    );
    assert!(!desk.0.join("asked").exists(), "checks ran for nothing");
}

#[test]
fn a_wrong_game_or_version_is_refused() {
    let desk = Desk::new("words");
    desk.refuses(&["clean-plate"], "give a game and a version");
    desk.refuses(&["soup-bowl", "0.1.0"], "no game called soup-bowl");
    desk.refuses(&["../packaging/clean-plate", "0.2.0"], "not a game's name");
    for version in ["v0.2.0", "0.2", "0..2", "0.2.0.1", "0.2.", "", "0.2.0-beta"] {
        desk.refuses(&["clean-plate", version], "is not a version");
    }
    for version in ["0.1.9", "0.1.8", "0.0.99"] {
        desk.refuses(
            &["clean-plate", version],
            "clean-plate-v0.1.9 is already out",
        );
    }
}

/// A tag was once put on a commit that lacked its fix, because the commit had been turned
/// down and nobody looked.
#[test]
fn work_that_is_not_committed_and_pushed_is_refused() {
    let desk = Desk::new("state");
    fs::write(desk.work().join("fix"), "a fix").unwrap();
    desk.refuses(&["clean-plate", "0.2.0"], "not committed");

    desk.commit("A fix");
    desk.refuses(&["clean-plate", "0.2.0"], "on GitHub differ");

    desk.git(&["push", "--quiet", "origin", "main"]);
    desk.git(&["switch", "--quiet", "--create", "other"]);
    desk.refuses(&["clean-plate", "0.2.0"], "not the main branch");
}

#[test]
fn a_failing_check_or_push_is_refused() {
    let desk = Desk::new("checks");
    for (check, reason) in [
        ("nextest --version", "cargo-nextest is missing"),
        ("fmt --check", "formatting"),
        ("clippy --locked", "linter"),
        ("nextest run", "a test failed"),
    ] {
        desk.break_check(check);
        desk.refuses(&["clean-plate", "0.2.0"], reason);
    }

    desk.break_check("nothing");
    let hook = desk.0.join("github/hooks/pre-receive");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    desk.refuses(&["clean-plate", "0.2.0"], "could not be pushed");

    // GitHub turns down only the second game, and the first must not go out alone.
    fs::write(&hook, "#!/bin/sh\n").unwrap();
    let update = desk.0.join("github/hooks/update");
    fs::write(
        &update,
        "#!/bin/sh\ncase \"$1\" in *gem-drop*) exit 1 ;; esac\n",
    )
    .unwrap();
    fs::set_permissions(&update, fs::Permissions::from_mode(0o755)).unwrap();
    desk.refuses(
        &["clean-plate", "0.2.0", "gem-drop", "0.1.0"],
        "could not be pushed",
    );
}

#[test]
fn a_raspberry_pi_package_built_by_hand_is_never_published() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows/release.yml");
    let workflow = fs::read_to_string(path).unwrap();
    let (_, publish) = workflow.split_once("\n  publish:\n").unwrap();
    let first = publish.lines().next().unwrap().trim();
    assert_eq!(first, "if: github.event_name == 'push'");
}
