//! The script that installs every game, run with a stand-in for the internet.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// A computer that says it is a Raspberry Pi. Its `wget` knows only `released`, finds
/// nothing called anything else, and cannot reach `unreachable`.
struct Pi(PathBuf);

impl Pi {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("install-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        fs::create_dir_all(folder.join("home")).unwrap();
        let pi = Self(folder);
        pi.program("uname", "[ \"$1\" = -s ] && echo Linux || echo aarch64");
        pi.program(
            "wget",
            r#"echo "$4" >> "$HOME/links"
game="$(basename "$3" -pi5.tar.gz)"
case "$game" in
  clean-plate|storm-petrel) ;;
  gem-drop) exit 4 ;;
  *) exit 8 ;;
esac
mkdir -p "$HOME/made/$game"
echo "$game v9" > "$HOME/made/$game/VERSION"
printf '#!/bin/sh\necho "%s" >> "$HOME/ran"\n' "$game" > "$HOME/made/$game/install.sh"
chmod +x "$HOME/made/$game/install.sh"
tar -C "$HOME/made" -czf "$3" "$game""#,
        );
        pi
    }

    fn program(&self, name: &str, script: &str) {
        let file = self.0.join("bin").join(name);
        fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn install(&self, games: &[&str]) -> Output {
        let path = std::env::var("PATH").unwrap();
        Command::new(Path::new(ROOT).join("packaging/install-all.sh"))
            .args(games)
            .env("HOME", self.0.join("home"))
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .output()
            .unwrap()
    }

    fn note(&self, name: &str) -> String {
        fs::read_to_string(self.0.join("home").join(name)).unwrap_or_default()
    }
}

impl Drop for Pi {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn it_knows_every_game_that_is_packaged() {
    let script = fs::read_to_string(Path::new(ROOT).join("packaging/install-all.sh")).unwrap();
    let line = script.lines().find_map(|l| l.strip_prefix("ALL=")).unwrap();
    let mut known: Vec<&str> = line.trim_matches('"').split(' ').collect();
    known.sort_unstable();

    let mut packaged: Vec<String> = fs::read_dir(Path::new(ROOT).join("packaging"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|folder| folder.join("title").is_file())
        .map(|folder| folder.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    packaged.sort_unstable();
    assert_eq!(known, packaged);
}

#[test]
fn one_failure_does_not_stop_the_other_games() {
    let pi = Pi::new("all");
    let output = pi.install(&[]);
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    let complained = String::from_utf8_lossy(&output.stderr).into_owned();

    assert_eq!(pi.note("ran"), "storm-petrel\nclean-plate\n");
    assert!(
        said.contains("Installed: storm-petrel clean-plate\n"),
        "{said}"
    );
    assert!(
        said.contains("Not released yet: word-rocket brick-bounce playground-tag moon-guard\n"),
        "{said}"
    );
    assert!(complained.contains("Failed: gem-drop."), "{complained}");
    assert!(!output.status.success());

    let links = pi.note("links");
    let releases = "https://github.com/jo95017/2Dgames/releases";
    assert!(links.contains(&format!(
        "{releases}/latest/download/storm-petrel-pi5.tar.gz\n"
    )));
    assert!(links.contains(&format!(
        "{releases}/download/clean-plate/clean-plate-pi5.tar.gz\n"
    )));
}

#[test]
fn it_can_install_only_the_games_named() {
    let pi = Pi::new("one");
    assert!(pi.install(&["clean-plate"]).status.success());
    assert_eq!(pi.note("ran"), "clean-plate\n");

    let output = pi.install(&["clean-plate", "../elsewhere"]);
    assert!(!output.status.success());
    assert_eq!(
        pi.note("ran"),
        "clean-plate\n",
        "nothing more was installed"
    );
}

#[test]
fn it_refuses_another_kind_of_computer_before_downloading() {
    let pi = Pi::new("mac");
    pi.program("uname", "echo Darwin");
    assert!(!pi.install(&[]).status.success());
    assert_eq!(pi.note("links"), "");
}
