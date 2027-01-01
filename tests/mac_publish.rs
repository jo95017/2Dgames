//! Publishing the Mac package again after something went wrong, with a stand-in for GitHub and
//! a tap in a folder. The first time is in the acceptance tests. Only for a Mac, like those.
#![cfg(target_os = "macos")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Keeps one release for each tag in `github/`. As the real one does, it lets its owner
/// download a draft, and refuses to make a release that is there already.
const GITHUB: &str = r#"#!/bin/sh
echo "$2 $3" >> "$DESK/asked"
release="$DESK/github/$3"
case "$1 $2" in
  "release create")
    [ ! -e "$release" ] || { echo "a release with the same tag name already exists" >&2; exit 1; }
    mkdir -p "$release" && cp "$4" "$release/" && touch "$release/public" ;;
  "release edit")
    case " $* " in *" --draft=false --latest=false "*) touch "$release/public" ;; *) exit 1 ;; esac ;;
  "release download")
    [ -e "$release" ] || { echo "release not found" >&2; exit 1; }
    while [ "$1" != --dir ]; do shift; done
    mkdir -p "$2" && cp "$release/"*.zip "$2/" ;;
  *) exit 1 ;;
esac
"#;

struct Desk(PathBuf);

impl Desk {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("publish-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        let desk = Self(folder);
        desk.program("bin/gh", GITHUB);
        desk.git(&["init", "--quiet", "--bare", "tap.git"]);
        desk.git(&["init", "--quiet", "--initial-branch=main", "tap"]);
        fs::create_dir(desk.0.join("tap/Casks")).unwrap();
        fs::write(desk.0.join("tap/Casks/other.rb"), "other\n").unwrap();
        desk.tap(&["remote", "add", "origin", "../tap.git"]);
        desk.tap(&["add", "--all"]);
        desk.tap(&["commit", "--quiet", "--message", "First"]);
        desk.tap(&["push", "--quiet", "--set-upstream", "origin", "main"]);
        desk
    }

    fn program(&self, name: &str, script: &str) {
        let file = self.0.join(name);
        fs::write(&file, script).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn command(&self, program: impl AsRef<Path>) -> Command {
        let path = std::env::var("PATH").unwrap();
        let mut command = Command::new(program.as_ref());
        command
            .current_dir(&self.0)
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .env("DESK", &self.0)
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

    fn tap(&self, words: &[&str]) -> String {
        self.git(&[&["-C", "tap"], words].concat())
    }

    /// Publishes a package of `version` that holds `words`.
    fn publish(&self, version: &str, words: &str) -> Output {
        let zip = self.0.join(format!("2d-games-{version}-mac.zip"));
        fs::write(&zip, words).unwrap();
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging/mac-publish.sh");
        self.command(script)
            .arg(zip)
            .arg(self.0.join("tap"))
            .output()
            .unwrap()
    }

    fn publishes(&self, version: &str, words: &str) {
        let output = self.publish(version, words);
        assert!(output.status.success(), "{output:?}");
    }

    fn refuses(&self, version: &str, words: &str, reason: &str) {
        let before = self.tap_history();
        let output = self.publish(version, words);
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{output:?}");
        assert!(said.contains(reason), "{said}");
        assert_eq!(before, self.tap_history());
    }

    /// The message of every change that reached the tap, newest first.
    fn tap_history(&self) -> String {
        self.git(&["--git-dir", "tap.git", "log", "--format=%s", "main"])
    }

    fn released(&self, version: &str) -> PathBuf {
        let name = format!("github/mac-{version}/2d-games-{version}-mac.zip");
        self.0.join(name)
    }

    fn times_made(&self) -> usize {
        let asked = fs::read_to_string(self.0.join("asked")).unwrap();
        asked
            .lines()
            .filter(|line| line.starts_with("create"))
            .count()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_second_run_lists_what_the_first_only_published() {
    let desk = Desk::new("again");
    desk.program("tap.git/hooks/pre-receive", "#!/bin/sh\nexit 1\n");
    desk.refuses("1.0.0", "games", "");
    assert!(desk.released("1.0.0").exists());

    fs::remove_file(desk.0.join("tap.git/hooks/pre-receive")).unwrap();
    // On GitHub a second run has a new clone. Here it still has the change that was not taken.
    desk.publishes("1.0.0", "games");
    assert_eq!(desk.tap_history(), "2D Games 1.0.0\nFirst\n");
    assert_eq!(desk.times_made(), 1);

    desk.publishes("1.0.0", "games");
    assert_eq!(desk.tap_history(), "2D Games 1.0.0\nFirst\n");
}

#[test]
fn a_published_package_is_never_replaced() {
    let desk = Desk::new("other");
    desk.publishes("1.0.0", "games");
    desk.refuses("1.0.0", "other games", "was left alone");
    assert_eq!(fs::read_to_string(desk.released("1.0.0")).unwrap(), "games");
}

#[test]
fn a_draft_left_by_an_interrupted_run_is_published() {
    let desk = Desk::new("draft");
    let draft = desk.released("1.0.0");
    fs::create_dir_all(draft.parent().unwrap()).unwrap();
    fs::write(&draft, "games").unwrap();
    desk.publishes("1.0.0", "games");
    assert!(draft.with_file_name("public").exists());
    assert_eq!(desk.times_made(), 0);
    assert_eq!(desk.tap_history(), "2D Games 1.0.0\nFirst\n");
}

#[test]
fn an_old_release_run_again_does_not_replace_a_newer_listing() {
    let desk = Desk::new("old");
    desk.publishes("1.0.9", "games");
    desk.publishes("1.0.10", "newer games");
    desk.refuses("1.0.9", "games", "already lists 1.0.10");
}

#[test]
fn something_that_is_not_a_package_or_a_tap_is_refused() {
    let desk = Desk::new("wrong");
    desk.refuses("1.0", "games", "is not a Mac package");
    fs::rename(desk.0.join("tap/Casks"), desk.0.join("tap/Other")).unwrap();
    desk.refuses("1.0.0", "games", "is not a Homebrew tap");
    assert!(!desk.0.join("github").exists());
}
