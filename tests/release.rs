//! The script that publishes a game, run in a small repository with a stand-in for GitHub
//! and for cargo.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/release.sh");

/// A folder with a repository in `work`, whose origin is `github`. Clean Plate v0.1.9 is out.
struct Desk(PathBuf);

impl Desk {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("release-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        fs::create_dir_all(folder.join("work/packaging/clean-plate")).unwrap();
        let desk = Self(folder);

        // Writes down what it was asked, and fails at what `broken` names.
        let cargo = desk.0.join("bin/cargo");
        let script = "#!/bin/sh\necho \"$1\" >> ../asked\n[ \"$1\" != \"$(cat ../broken)\" ]\n";
        fs::write(&cargo, script).unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        desk.break_check("nothing");

        fs::copy(SCRIPT, desk.work().join("packaging/release.sh")).unwrap();
        fs::write(
            desk.work().join("packaging/clean-plate/title"),
            "Clean Plate\n",
        )
        .unwrap();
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
    assert_eq!(asked, "fmt\nclippy\ntest\n");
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
        ("fmt", "formatting"),
        ("clippy", "linter"),
        ("test", "a test failed"),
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
}
