//! The script that installs every game, run with a stand-in for the internet.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// A computer that says it is a Raspberry Pi, with no games. Its `wget` can fetch Clean Plate
/// and Storm Petrel, cannot reach Gem Drop, and finds that Word Rocket has a tag but no package
/// yet. No other game has a tag.
struct Pi(PathBuf);

impl Pi {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("install-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        fs::create_dir_all(folder.join("home")).unwrap();
        let pi = Self(folder);
        pi.program("uname", "[ \"$1\" = -s ] && echo Linux || echo aarch64");
        // Nothing outside the folder is touched: this only writes down what was asked of it,
        // and keeps the files it was given.
        pi.program("id", "echo 1000");
        pi.program("xdg-user-dir", "echo \"$HOME/Desktop\"");
        pi.program(
            "sudo",
            r#"echo "$*" >> "$HOME/admin"
[ "$2" != -m ] || cp "$4" "$HOME/placed-$(basename "$5")""#,
        );
        pi.program(
            "wget",
            r#"echo "$4" >> "$HOME/links"
if [ "$3" = update.png ]; then
  [ ! -e "$HOME/no-icon" ] || exit 4
  echo picture > "$3"
  exit
fi
if [ "$3" = versions ]; then
  if [ -e "$HOME/login-page" ]; then echo "<html>Log in</html>" > "$3"; exit; fi
  for game in clean-plate storm-petrel gem-drop word-rocket; do
    echo "003f0123 refs/tags/$game-v9"
  done > "$3"
  exit
fi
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
        said.contains(
            "Not released yet: word-rocket brick-bounce playground-tag moon-guard castle-cannon legion-bridge river-hop robot-orders tile-palace moon-cheese creature-detective museum-night-1 museum-night-2 museum-night-3 stamp-mystery fairy-lights tea-tray-derby snail-trail picnic-chess\n"
        ),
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
fn a_reply_without_any_versions_is_a_failure() {
    let pi = Pi::new("login");
    fs::write(pi.0.join("home/login-page"), "").unwrap();
    let output = pi.install(&[]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("could not be looked up"));
    assert_eq!(pi.note("ran"), "");
}

#[test]
fn a_file_in_the_way_of_the_games_folder_stops_it_before_installing() {
    let pi = Pi::new("in-the-way");
    fs::create_dir_all(pi.0.join("home/Desktop")).unwrap();
    fs::write(pi.0.join("home/Desktop/games"), "mine").unwrap();
    let output = pi.install(&[]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("could not be made"));
    assert_eq!(pi.note("ran"), "");
    assert_eq!(pi.note("Desktop/games"), "mine");
}

/// An update that fails partway must leave the old game working, and a half-copied game must
/// not look finished to the installer, which goes by its version.
#[test]
fn a_package_replaces_the_old_game_only_when_the_new_one_is_complete() {
    let script = fs::read_to_string(Path::new(ROOT).join("packaging/install.sh")).unwrap();
    let steps = script.split("install_for_everyone() {").nth(1).unwrap();
    let steps = steps.split("\n}").next().unwrap();
    let (before, after) = steps.split_once("rm -rf \"$home\" &&").unwrap();
    assert!(before.contains("\"$DIR/VERSION\""), "{steps}");
    assert!(!before.contains("\"$home/"), "{steps}");
    assert_eq!(after.trim(), "$as_admin mv \"$home.new\" \"$home\"");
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

#[test]
fn it_puts_an_icon_on_the_desktop_that_updates_every_game() {
    let pi = Pi::new("icon");
    assert!(pi.install(&["clean-plate"]).status.success());

    // A link to the menu, because the desktop asks before running anything else.
    let icon = pi.note("Desktop/2dgames-update.desktop");
    let menu = "/usr/local/share/applications/2dgames-update.desktop";
    assert!(icon.contains("Type=Link\n"), "{icon}");
    assert!(icon.contains(&format!("URL={menu}\n")), "{icon}");
    assert!(pi.note("admin").contains(menu));

    let entry = pi.note("placed-2dgames-update.desktop");
    let updater = "/opt/2dgames-update/update.sh";
    assert!(
        entry.contains(&format!("Exec=x-terminal-emulator -e {updater}\n")),
        "{entry}"
    );
    assert!(
        pi.note("admin")
            .contains(&format!("-m 755 update.sh {updater}\n"))
    );
}

/// Runs the updater that the installer made, with `script` as the newest installer.
fn update(pi: &Pi, script: &str) -> String {
    let home = pi.0.join("home");
    fs::write(home.join("newest"), script).unwrap();
    pi.program(
        "wget",
        r#"echo "$4" > "$HOME/asked"; cp "$HOME/newest" "$3""#,
    );
    let path = std::env::var("PATH").unwrap();
    let output = Command::new("sh")
        .arg(home.join("placed-update.sh"))
        .env("HOME", &home)
        .env("PATH", format!("{}:{path}", pi.0.join("bin").display()))
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn the_updater_runs_the_newest_installer_and_says_how_it_went() {
    let pi = Pi::new("updater");
    pi.install(&["clean-plate"]);

    let said = update(&pi, "echo \"given $# names\"");
    assert!(said.contains("given 0 names\n"), "{said}");
    assert!(said.contains("The games are up to date.\n"), "{said}");
    assert!(said.contains("Press Enter"), "{said}");
    assert_eq!(
        pi.note("asked"),
        "https://raw.githubusercontent.com/jo95017/2Dgames/main/packaging/install-all.sh\n"
    );

    let said = update(&pi, "exit 1");
    assert!(said.contains("Something went wrong."), "{said}");
    assert!(!said.contains("up to date"), "{said}");
}

#[test]
fn without_the_icon_the_games_are_still_installed() {
    let pi = Pi::new("no-icon");
    fs::write(pi.0.join("home/no-icon"), "").unwrap();
    let output = pi.install(&["clean-plate"]);
    assert!(output.status.success());
    assert_eq!(pi.note("ran"), "clean-plate\n");
    assert!(String::from_utf8_lossy(&output.stderr).contains("could not be added"));
    assert_eq!(pi.note("Desktop/2dgames-update.desktop"), "");
}
